#ifndef ASTRAL_TEST
#include <ntifs.h>
#else
#include <string.h>
#ifdef _MSC_VER
#include <windows.h>
#endif
#endif
#include "astral_bridge.h"

static AstralShmV2* shared;

#ifndef ASTRAL_TEST
static HANDLE section;
static PMDL pages;
static void* view;
static bool locked;
static bool watching;
static void ProcessLifetime(HANDLE, HANDLE processId, BOOLEAN creating);

void AstralStop()
{
    // Drain process notifications before releasing the locked mapping.
    if (watching) {
        PsSetCreateProcessNotifyRoutine(ProcessLifetime, TRUE);
        watching = false;
    }
    if (shared) {
        InterlockedAnd64(reinterpret_cast<volatile LONG64*>(&shared->pool_flags),
                         ~static_cast<LONG64>(ASTRAL_SERVER));
        shared = nullptr;
    }
    if (locked) MmUnlockPages(pages);
    if (pages) IoFreeMdl(pages);
    if (view) ZwUnmapViewOfSection(ZwCurrentProcess(), view);
    if (section) ZwClose(section);
    locked = false;
    pages = nullptr;
    view = nullptr;
    section = nullptr;
}

static NTSTATUS MapSection()
{
    // DriverEntry and DriverUnload run in the system process. Global\ in
    // Win32 resolves to the system session's BaseNamedObjects directory.
    UNICODE_STRING name = RTL_CONSTANT_STRING(L"\\BaseNamedObjects\\AstralAudio_Shm_v2");
    SECURITY_DESCRIPTOR sd;
    NTSTATUS status = RtlCreateSecurityDescriptor(&sd, SECURITY_DESCRIPTOR_REVISION);
    if (!NT_SUCCESS(status)) return status;
    alignas(ULONG) UCHAR storage[sizeof(ACL) + 3 * (sizeof(ACCESS_ALLOWED_ACE) + sizeof(SID) + SID_MAX_SUB_AUTHORITIES * sizeof(ULONG))];
    PACL acl = reinterpret_cast<PACL>(storage);
    status = RtlCreateAcl(acl, sizeof(storage), ACL_REVISION);
    if (!NT_SUCCESS(status)) return status;
    const ACCESS_MASK access = SECTION_MAP_READ | SECTION_MAP_WRITE | SECTION_QUERY;
    status = RtlAddAccessAllowedAce(acl, ACL_REVISION, access, SeExports->SeAuthenticatedUsersSid);
    if (!NT_SUCCESS(status)) return status;
    status = RtlAddAccessAllowedAce(acl, ACL_REVISION, access, SeExports->SeAliasAdminsSid);
    if (!NT_SUCCESS(status)) return status;
    status = RtlAddAccessAllowedAce(acl, ACL_REVISION, SECTION_ALL_ACCESS, SeExports->SeLocalSystemSid);
    if (!NT_SUCCESS(status)) return status;
    status = RtlSetDaclSecurityDescriptor(&sd, TRUE, acl, FALSE);
    if (!NT_SUCCESS(status)) return status;

    OBJECT_ATTRIBUTES attrs;
    InitializeObjectAttributes(&attrs, &name, OBJ_KERNEL_HANDLE | OBJ_CASE_INSENSITIVE, nullptr, &sd);
    LARGE_INTEGER size;
    size.QuadPart = sizeof(AstralShmV2);
    // Never open an existing object with untrusted size or backing store.
    status = ZwCreateSection(&section, access, &attrs, &size, PAGE_READWRITE, SEC_COMMIT, nullptr);
    if (!NT_SUCCESS(status)) return status;
    DbgPrintEx(DPFLTR_IHVDRIVER_ID, DPFLTR_INFO_LEVEL, "AstralAudio: section created\n");
    SIZE_T bytes = sizeof(AstralShmV2);
    status = ZwMapViewOfSection(section, ZwCurrentProcess(), &view, 0, 0, nullptr,
                                &bytes, ViewUnmap, 0, PAGE_READWRITE);
    if (!NT_SUCCESS(status)) return status;

    // Lock before publication. Only the nonpageable system alias is used by DPCs.
    pages = IoAllocateMdl(view, sizeof(AstralShmV2), FALSE, FALSE, nullptr);
    if (!pages) return STATUS_INSUFFICIENT_RESOURCES;
    __try {
        MmProbeAndLockPages(pages, KernelMode, IoModifyAccess);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return GetExceptionCode();
    }
    locked = true;
    shared = static_cast<AstralShmV2*>(MmGetSystemAddressForMdlSafe(
        pages, NormalPagePriority | MdlMappingNoExecute));
    if (!shared) return STATUS_INSUFFICIENT_RESOURCES;

    RtlZeroMemory(shared, sizeof(*shared));
    shared->abi_version = ASTRAL_ABI_VERSION_V2;
    shared->sample_rate = ASTRAL_SAMPLE_RATE;
    shared->channels = ASTRAL_CHANNELS;
    shared->frame_capacity = ASTRAL_CAPACITY;
    shared->cable_count = ASTRAL_CABLE_COUNT;
    shared->slot_stride = ASTRAL_SLOT_STRIDE;
    shared->mapping_size = ASTRAL_MAPPING_SIZE_V2;
    // Advertise every registered render slot before publishing magic.
    for (auto& slot : shared->slots)
        slot.active_flags.value = ASTRAL_RENDER_ACTIVE;
    status = PsSetCreateProcessNotifyRoutine(ProcessLifetime, FALSE);
    if (!NT_SUCCESS(status)) return status;
    watching = true;
    shared->pool_flags = ASTRAL_SERVER;
    InterlockedExchange(reinterpret_cast<volatile LONG*>(&shared->magic), ASTRAL_MAGIC);
    return STATUS_SUCCESS;
}

NTSTATUS AstralStart()
{
    NTSTATUS status = MapSection();
    DbgPrintEx(DPFLTR_IHVDRIVER_ID, NT_SUCCESS(status) ? DPFLTR_INFO_LEVEL : DPFLTR_ERROR_LEVEL,
               "AstralAudio: section create/map %s (0x%08X)\n",
               NT_SUCCESS(status) ? "ready" : "failed", static_cast<ULONG>(status));
    if (!NT_SUCCESS(status)) AstralStop();
    return status;
}
#endif

// Acquire/release on counters orders the aligned atomic sample accesses.
// The peer can change any word, so never use shared sizes or unchecked offsets.
static uint32_t acquire(AstralCounter& c)
{
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    return __atomic_load_n(&c.value, __ATOMIC_ACQUIRE);
#else
    return static_cast<uint32_t>(InterlockedCompareExchange(reinterpret_cast<volatile LONG*>(&c.value), 0, 0));
#endif
}

static void publish(AstralCounter& c, uint32_t value)
{
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    __atomic_store_n(&c.value, value, __ATOMIC_RELEASE);
#else
    InterlockedExchange(reinterpret_cast<volatile LONG*>(&c.value), static_cast<LONG>(value));
#endif
}

// Keep CLIENT occupied until every generation has been invalidated. The
// two DPCs reset their own cursors before acknowledging a successor.
static void ReleaseExitedOwner(uint32_t pid)
{
    if (!pid) return;
    using Claim = unsigned long long;
    const Claim claim = (Claim(pid) << 32) | ASTRAL_SERVER | ASTRAL_CLIENT;
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    auto state = reinterpret_cast<uint64_t*>(&shared->pool_flags);
    if (__atomic_load_n(state, __ATOMIC_ACQUIRE) != claim) return;
#else
    auto state = reinterpret_cast<volatile LONG64*>(&shared->pool_flags);
    if (Claim(InterlockedCompareExchange64(state, 0, 0)) != claim) return;
#endif
    for (auto& slot : shared->slots) {
        const auto command = acquire(slot.command);
        if (command & ASTRAL_ENABLED)
            publish(slot.command, (command + 2u) & ~ASTRAL_ENABLED);
    }
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    __atomic_store_n(state, ASTRAL_SERVER, __ATOMIC_RELEASE);
#else
    InterlockedCompareExchange64(state, ASTRAL_SERVER, static_cast<LONG64>(claim));
#endif
}

#ifndef ASTRAL_TEST
static void ProcessLifetime(HANDLE, HANDLE processId, BOOLEAN creating)
{
    if (!creating) ReleaseExitedOwner(HandleToULong(processId));
}
#endif

static void increment(AstralCounter& c)
{
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    __atomic_fetch_add(&c.value, 1u, __ATOMIC_RELAXED);
#else
    InterlockedIncrement(reinterpret_cast<volatile LONG*>(&c.value));
#endif
}

static uint32_t decode(const uint8_t* p, unsigned bits)
{
    if (!bits) {
        uint32_t word;
        memcpy(&word, p, sizeof(word));
        return word;
    }
    uint32_t raw = p[0] | (uint32_t(p[1]) << 8);
    if (bits >= 24) raw |= uint32_t(p[2]) << 16;
    if (bits == 32) raw |= uint32_t(p[3]) << 24;
    float sample = float(int32_t(raw << (32 - bits))) * (1.0f / 2147483648.0f);
    uint32_t word;
    memcpy(&word, &sample, sizeof(word));
    return word;
}

static void encode(uint8_t* p, unsigned bits, uint32_t word)
{
    if (!bits) {
        memcpy(p, &word, sizeof(word));
        return;
    }
    float sample;
    memcpy(&sample, &word, sizeof(sample));
    if ((word & 0x7f800000u) == 0x7f800000u) sample = 0;
    const uint32_t scale = 1u << (bits - 1);
    uint32_t raw = sample >= 1 ? scale - 1 : sample <= -1 ? scale :
                   uint32_t(int32_t(sample * float(scale)));
    for (unsigned i = 0; i < bits / 8; ++i) p[i] = uint8_t(raw >> (8 * i));
}

// Never trust the writable header for the number of installed endpoints.
static AstralCableSlot* endpoint(uint32_t cable, uint32_t direction)
{
    if (!shared || cable >= ASTRAL_CABLE_COUNT) return nullptr;
    auto& s = shared->slots[cable];
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    __atomic_fetch_or(&s.active_flags.value, direction, __ATOMIC_RELAXED);
#else
    InterlockedOr(reinterpret_cast<volatile LONG*>(&s.active_flags.value), direction);
#endif
    return &s;
}

static bool connected()
{
#if defined(ASTRAL_TEST) && !defined(_MSC_VER)
    const auto flags = __atomic_load_n(&shared->pool_flags, __ATOMIC_ACQUIRE);
#else
    const auto flags = static_cast<uint32_t>(InterlockedCompareExchange64(
        reinterpret_cast<volatile LONG64*>(&shared->pool_flags), 0, 0));
#endif
    return flags == (ASTRAL_SERVER | ASTRAL_CLIENT);
}

void write_render_frames(uint32_t cable, const uint8_t* data, uint32_t frames, unsigned bits)
{
    auto s = endpoint(cable, ASTRAL_RENDER_ACTIVE);
    if (!s) return;
    const auto command = acquire(s->command);
    if (acquire(s->render_ack) != command) {
        // The client cannot consume until we publish the reset.
        publish(s->render_write_pos, acquire(s->render_read_pos));
        publish(s->render_ack, command);
    }
    if ((command & ASTRAL_ENABLED) && connected()) {
        const uint32_t start = acquire(s->render_write_pos);
        const uint32_t used = start - acquire(s->render_read_pos);
        const uint32_t room = used <= ASTRAL_CAPACITY ? ASTRAL_CAPACITY - used : 0;
        const uint32_t count = frames < room ? frames : room;
        for (uint32_t i = 0; i < count; ++i) {
            auto slot = reinterpret_cast<volatile uint32_t*>(
                &s->render_samples[((start + i) & (ASTRAL_CAPACITY - 1)) * 2]);
            for (unsigned ch = 0; ch < 2; ++ch) {
                slot[ch] = decode(data, bits);
                data += bits ? bits / 8 : 4;
            }
        }
        publish(s->render_write_pos, start + count);
        if (count != frames) increment(s->xrun_count);
    }
    increment(s->heartbeat);
}

void read_capture_frames(uint32_t cable, uint8_t* data, uint32_t frames, unsigned bits,
                         uint32_t periodFrames, uint32_t& startupRemaining)
{
    const unsigned width = bits ? bits / 8 : 4;
    uint32_t count = 0;
    auto s = endpoint(cable, ASTRAL_CAPTURE_ACTIVE);
    if (s) {
        const auto command = acquire(s->command);
        const bool changed = acquire(s->capture_ack) != command;
        if (changed || !(command & ASTRAL_ENABLED)) {
            // The client cannot supply this first period before the ack.
            publish(s->capture_read_pos, acquire(s->capture_write_pos));
            if (changed) {
                // A DMA wrap or late discard can split the first period across reads.
                startupRemaining = periodFrames > frames ? periodFrames - frames : 0;
                publish(s->capture_ack, command);
            }
            memset(data, 0, size_t(frames) * 2 * width);
            return;
        }
    }
    if (s && connected()) {
        const uint32_t start = acquire(s->capture_read_pos);
        const uint32_t used = acquire(s->capture_write_pos) - start;
        if (used <= ASTRAL_CAPACITY) count = frames < used ? frames : used;
        for (uint32_t i = 0; i < count; ++i) {
            auto slot = reinterpret_cast<volatile uint32_t*>(
                &s->capture_samples[((start + i) & (ASTRAL_CAPACITY - 1)) * 2]);
            for (unsigned ch = 0; ch < 2; ++ch) {
                encode(data, bits, slot[ch]);
                data += width;
            }
        }
        publish(s->capture_read_pos, start + count);
        // Once the client has supplied audio, even a short period is a real underrun.
        if (count) startupRemaining = 0;
        if (count != frames && frames > startupRemaining) increment(s->xrun_count);
        startupRemaining = startupRemaining > frames ? startupRemaining - frames : 0;
    }
    if (count < frames) memset(data, 0, size_t(frames - count) * 2 * width);
}

// VM smoke test. Build with MSVC /EHsc and link ole32.lib uuid.lib.
#define NOMINMAX
#include <windows.h>
#pragma comment(lib, "winmm.lib")
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <endpointvolume.h>
#include <devicetopology.h>
#include <functiondiscoverykeys_devpkey.h>
#include <wrl/client.h>
#include <cstdio>
#include <initializer_list>
#include <cmath>
#include "../shared/astral_shm.h"
using Microsoft::WRL::ComPtr;
#define CHECK(x)                                                                                             \
    do                                                                                                       \
    {                                                                                                        \
        HRESULT hr_ = (x);                                                                                   \
        if (FAILED(hr_))                                                                                     \
        {                                                                                                    \
            printf("%s: %08lx\n", #x, hr_);                                                                  \
            throw 1;                                                                                         \
        }                                                                                                    \
    } while (0)
#define REQUIRE(x)                                                                                           \
    do                                                                                                       \
    {                                                                                                        \
        if (!(x))                                                                                            \
        {                                                                                                    \
            printf("failed: %s\n", #x);                                                                      \
            throw 1;                                                                                         \
        }                                                                                                    \
    } while (0)
constexpr unsigned N = ASTRAL_CABLE_COUNT;
struct Port
{
    ComPtr<IMMDevice> device;
    ComPtr<IAudioEndpointVolume> volume;
    ComPtr<IAudioClient> client;
    ComPtr<IAudioRenderClient> render;
    ComPtr<IAudioCaptureClient> capture;
    float oldLevel{};
    BOOL oldMute{};
    bool saved{};
    UINT32 size{}, phase{};
    ~Port()
    {
        if (client)
            client->Stop();
        if (saved)
        {
            volume->SetMasterVolumeLevelScalar(oldLevel, nullptr);
            volume->SetMute(oldMute, nullptr);
        }
    }
    void prepare()
    {
        CHECK(device->Activate(__uuidof(IAudioEndpointVolume), CLSCTX_ALL, nullptr, &volume));
        CHECK(volume->GetMasterVolumeLevelScalar(&oldLevel));
        CHECK(volume->GetMute(&oldMute));
        saved = true;
        CHECK(volume->SetMute(FALSE, nullptr));
        CHECK(volume->SetMasterVolumeLevelScalar(1, nullptr));
    }
    void start(bool input)
    {
        CHECK(device->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr, &client));
        WAVEFORMATEX *fmt;
        CHECK(client->GetMixFormat(&fmt));
        printf("mix %lu Hz %u channels %u bits\n", fmt->nSamplesPerSec, fmt->nChannels, fmt->wBitsPerSample);
        REQUIRE(fmt->nSamplesPerSec == 48000 && fmt->nChannels == 2 && fmt->wBitsPerSample == 32);
        CHECK(client->Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1000000, 0, fmt, nullptr));
        CoTaskMemFree(fmt);
        CHECK(client->GetBufferSize(&size));
        if (input)
            CHECK(client->GetService(IID_PPV_ARGS(&capture)));
        else
            CHECK(client->GetService(IID_PPV_ARGS(&render)));
        CHECK(client->Start());
    }
    void send(unsigned id)
    {
        UINT32 used;
        CHECK(client->GetCurrentPadding(&used));
        UINT32 n = size - used;
        if (!n)
            return;
        BYTE *ptr;
        CHECK(render->GetBuffer(n, &ptr));
        auto p = reinterpret_cast<float *>(ptr);
        for (UINT32 j = 0; j < n; j++)
        {
            // Each cable has a distinct stereo ratio, invariant under common gain.
            float sample = (++phase % (48 + 2 * id) < 24 + id) ? .25f : -.25f;
            p[2 * j] = sample;
            p[2 * j + 1] = sample * (id + 1) / 8;
        }
        CHECK(render->ReleaseBuffer(n, 0));
    }

    unsigned hits{}, bleed{}, frames{};
    void drain(unsigned expected)
    {
        UINT32 n;
        while (true)
        {
            CHECK(capture->GetNextPacketSize(&n));
            if (!n)
                return;
            BYTE *ptr;
            DWORD flags;
            CHECK(capture->GetBuffer(&ptr, &n, &flags, nullptr, nullptr));
            frames += n;
            if (!(flags & AUDCLNT_BUFFERFLAGS_SILENT))
            {
                auto p = reinterpret_cast<float *>(ptr);
                for (UINT32 i = 0; i < n; i++)
                {
                    float l = p[2 * i], r = p[2 * i + 1];
                    hits += fabs(l) > .01;
                    bleed += !std::isfinite(l) || !std::isfinite(r) ||
                             fabs(r - l * (expected + 1) / 8) > .001 ||
                             (fabs(l) <= .01 && (l != 0 || r != 0));
                }
            }
            CHECK(capture->ReleaseBuffer(n));
        }
    }
};

static volatile LONG *word(uint32_t &v)
{
    return reinterpret_cast<volatile LONG *>(&v);
}
static uint32_t load(AstralCounter &c)
{
    return InterlockedCompareExchange(word(c.value), 0, 0);
}
static void store(AstralCounter &c, uint32_t v)
{
    InterlockedExchange(word(c.value), v);
}
static void enable(AstralCableSlot &s, bool on)
{
    store(s.command, ((load(s.command) + 2) & ~1u) | unsigned(on));
}
struct View
{
    AstralShmV2 *pool{};
    ~View()
    {
        if (!pool)
            return;
        for (unsigned i = 0; i < N; i++)
            enable(pool->slots[i], false);
        InterlockedAnd64(reinterpret_cast<volatile LONG64 *>(&pool->pool_flags), ASTRAL_SERVER);
        UnmapViewOfFile(pool);
    }
    void open()
    {
        HANDLE h = OpenFileMappingW(FILE_MAP_READ | FILE_MAP_WRITE, FALSE, ASTRAL_MAPPING_NAME_V2);
        REQUIRE(h);
        auto p = static_cast<AstralShmV2 *>(
            MapViewOfFile(h, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, sizeof(AstralShmV2)));
        CloseHandle(h);
        REQUIRE(p && InterlockedCompareExchange(word(p->magic), 0, 0) == ASTRAL_MAGIC);
        REQUIRE(p->abi_version == 2 && p->cable_count == 8 && p->mapping_size == sizeof(*p));
        const LONG64 claim = (LONG64(GetCurrentProcessId()) << 32) | ASTRAL_SERVER | ASTRAL_CLIENT;
        REQUIRE(InterlockedCompareExchange64(reinterpret_cast<volatile LONG64 *>(&p->pool_flags),
                                             claim, ASTRAL_SERVER) == ASTRAL_SERVER);
        pool = p;
    }
};
static void route(AstralCableSlot &src, AstralCableSlot &dst, bool silence)
{
    const auto cmd = load(dst.command);
    if (!(cmd & 1) || load(dst.capture_ack) != cmd)
        return;
    auto w = load(dst.capture_write_pos);
    auto used = w - load(dst.capture_read_pos);
    REQUIRE(used <= ASTRAL_CAPACITY);
    auto r = load(src.render_read_pos);
    const auto sourceCommand = load(src.command);
    auto available =
        (sourceCommand & 1) && load(src.render_ack) == sourceCommand ? load(src.render_write_pos) - r : 0;
    REQUIRE(available <= ASTRAL_CAPACITY);
    volatile float *capture = dst.capture_samples;
    const volatile float *render = src.render_samples;
    // Prime with silence before the first render period is available.
    if (used == 0)
    {
        while (used + available < 3840)
        {
            ++used;
            auto j = (w++ % ASTRAL_CAPACITY) * 2;
            capture[j] = 0;
            capture[j + 1] = 0;
        }
    }
    for (unsigned i = 0; i < available && used < ASTRAL_CAPACITY; i++, used++, r++, w++)
    {
        for (unsigned ch = 0; ch < 2; ch++)
            capture[2 * (w % ASTRAL_CAPACITY) + ch] =
                silence ? 0 : render[2 * (r % ASTRAL_CAPACITY) + ch];
    }
    store(dst.capture_write_pos, w);
    if (available)
        store(src.render_read_pos, r);
}
static void run()
{
    ComPtr<IMMDeviceEnumerator> enumerator;
    CHECK(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&enumerator)));
    Port ports[2 * N];
    unsigned count = 0;
    for (auto flow : {eRender, eCapture})
    {
        ComPtr<IMMDeviceCollection> devices;
        CHECK(enumerator->EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE, &devices));
        UINT n;
        CHECK(devices->GetCount(&n));
        for (UINT i = 0; i < n; i++)
        {
            ComPtr<IMMDevice> dev;
            ComPtr<IPropertyStore> props;
            CHECK(devices->Item(i, &dev));
            CHECK(dev->OpenPropertyStore(STGM_READ, &props));
            PROPVARIANT v{};
            CHECK(props->GetValue(PKEY_Device_FriendlyName, &v));
            if (v.vt == VT_LPWSTR && wcsstr(v.pwszVal, L"(AstralAudio Virtual Audio Device)"))
            {
                printf("%s %ls\n", flow == eRender ? "Render" : "Capture", v.pwszVal);
                count++;
                ComPtr<IDeviceTopology> topology, adapter;
                ComPtr<IConnector> pin, external;
                ComPtr<IPart> part;
                CHECK(dev->Activate(__uuidof(IDeviceTopology), CLSCTX_ALL, nullptr, &topology));
                CHECK(topology->GetConnector(0, &pin));
                CHECK(pin->GetConnectedTo(&external));
                CHECK(external.As(&part));
                GUID subtype;
                LPWSTR name;
                CHECK(part->GetSubType(&subtype));
                CHECK(part->GetName(&name));
                printf("pin %ls %lx\n", name, subtype.Data1);
                CoTaskMemFree(name);
                CHECK(part->GetTopologyObject(&adapter));
                LPWSTR path;
                CHECK(adapter->GetDeviceId(&path));
                printf("%ls\n", path);
                _wcslwr_s(path, wcslen(path) + 1);
                auto prefix = flow == eRender ? L"topologyspeaker" : L"topologymicarray";
                auto ref = wcsstr(path, prefix);
                REQUIRE(ref);
                ref += wcslen(prefix);
                unsigned number = *ref >= L'1' && *ref <= L'8' ? unsigned(*ref - L'0') : 1;
                wchar_t expected[128];
                auto label = number > 2 ? L"AstralAudio Virtual Cable" :
                             flow == eRender ? L"Astral Virtual Output" : L"Astral Virtual Mic";
                swprintf_s(expected, L"%ls %u (AstralAudio Virtual Audio Device)", label, number);
                REQUIRE(wcscmp(v.pwszVal, expected) == 0);
                auto &port = ports[(flow == eRender ? 0 : N) + number - 1];
                REQUIRE(!port.device);
                port.device = dev;
                CoTaskMemFree(path);
            }
            PropVariantClear(&v);
        }
    }
    REQUIRE(count == 2 * N);
    for (auto &p : ports)
        REQUIRE(p.device);
    for (auto &p : ports)
        p.prepare();
    for (unsigned k : {0u, N - 1, N + 1, 2 * N - 2})
    {
        CHECK(ports[k].volume->SetMasterVolumeLevelScalar(.4f, nullptr));
        CHECK(ports[k].volume->SetMute(TRUE, nullptr));
        Sleep(100);
        for (unsigned i = 0; i < 2 * N; i++)
        {
            BOOL mute;
            float level;
            CHECK(ports[i].volume->GetMute(&mute));
            CHECK(ports[i].volume->GetMasterVolumeLevelScalar(&level));
            printf("%u mute=%d level=%f\n", i, mute, level);
            REQUIRE(i == k ? mute && level < .6f : !mute && level > .99f);
        }
        CHECK(ports[k].volume->SetMasterVolumeLevelScalar(1, nullptr));
        CHECK(ports[k].volume->SetMute(FALSE, nullptr));
    }
    View view;
    view.open();
    auto s = view.pool->slots;
    uint32_t base[N];
    for (unsigned i = 0; i < N; ++i)
    {
        REQUIRE(load(s[i].active_flags) & 1);
        base[i] = load(s[i].xrun_count);
    }
    for (unsigned i = 0; i < 2 * N; ++i)
        ports[i].start(i >= N);
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    struct Timer
    {
        Timer()
        {
            timeBeginPeriod(1);
        }
        ~Timer()
        {
            timeEndPeriod(1);
        }
    } timer;
    for (int j = 0; j < 100; j++)
    {
        for (unsigned i = 0; i < N; i++)
        {
            ports[i].send(i);
            ports[N + i].drain(i);
        }
        Sleep(1);
    }
    for (unsigned i = 0; i < N; ++i)
        enable(s[i], true);
    // Cyclic permutations cover every pair without sharing a ring reader.
    for (unsigned stage = 0; stage < 4 * N; ++stage)
    {
        unsigned target = stage < N ? N : (stage - N) / 3;
        bool off = stage >= N && (stage - N) % 3 == 0;
        bool prime = stage >= N && (stage - N) % 3 == 1;
        if (off || prime)
            enable(s[target], prime);
        for (auto &p : ports)
            p.hits = p.bleed = p.frames = 0;
        auto start = GetTickCount64();
        bool measuring = false;
        ULONGLONG last = start, maxGap = 0;
        while (GetTickCount64() - start < 320)
        {
            auto now = GetTickCount64();
            if (now - last > maxGap) maxGap = now - last;
            last = now;
            if (!measuring && GetTickCount64() - start >= 160)
            {
                if (prime)
                    REQUIRE(!ports[N + target].hits && !ports[N + target].bleed);
                if (stage > N)
                    for (unsigned i = 0; i < N; ++i)
                        if (i != target)
                        {
                            auto &p = ports[N + i];
                            REQUIRE(p.hits && p.hits == p.frames && !p.bleed);
                        }
                for (auto &p : ports)
                    p.hits = p.bleed = p.frames = 0;
                measuring = true;
            }
            for (unsigned i = 0; i < N; i++)
                ports[i].send(i);
            for (unsigned i = 0; i < N; i++)
            {
                unsigned source = stage < N ? (i + stage) % N : i;
                route(s[source], s[i], prime && i == target);
                ports[N + i].drain(source);
            }
            Sleep(1);
        }
        for (unsigned i = 0; i < N; i++)
        {
            auto &p = ports[N + i];
            printf("longest poll gap %llu ms ", maxGap);
            printf("stage=%u cable=%u frames=%u signal=%u bleed=%u xruns=%u\n", stage, i + 1, p.frames,
                   p.hits, p.bleed, load(s[i].xrun_count) - base[i]);
            REQUIRE(load(s[i].render_ack) == load(s[i].command) &&
                    load(s[i].capture_ack) == load(s[i].command));
            REQUIRE(measuring && p.frames >= 4800 && p.bleed == 0);
            REQUIRE(i == target && (off || prime) ? p.hits == 0 : p.hits == p.frames);
        }
    }

    for (unsigned i = 0; i < N; i++)
        REQUIRE(load(s[i].xrun_count) == base[i]);
    puts("PASS: 64 routes, 8 toggle cycles, zero xruns");
}
int main()
{
    // Keep slow console writes out of the polling loop, including between stages.
    static char report[65536];
    if (setvbuf(stdout, report, _IOFBF, sizeof(report)) != 0)
        return 1;
    if (FAILED(CoInitializeEx(nullptr, COINIT_MULTITHREADED)))
        return 1;
    try
    {
        run();
    }
    catch (int)
    {
        return 1;
    }
    CoUninitialize();
}

#ifndef ASTRAL_SHM_H
#define ASTRAL_SHM_H

#include <stddef.h>
#include <stdint.h>

#define ASTRAL_MAPPING_NAME L"Global\\AstralAudio_Shm_v1"
#define ASTRAL_MAGIC 0x41535452u
#define ASTRAL_ABI_VERSION 1u
#define ASTRAL_SAMPLE_RATE 48000u
#define ASTRAL_CHANNELS 2u
#define ASTRAL_CAPACITY 4096u
#define ASTRAL_SERVER 1u
#define ASTRAL_CLIENT 2u

#ifdef _MSC_VER
#define ASTRAL_ALIGNED __declspec(align(64))
#else
#define ASTRAL_ALIGNED __attribute__((aligned(64)))
#endif

/* Windows little-endian. Use aligned 32-bit Interlocked operations or
 * equivalent atomics for magic and all counter values. Volatile alone is
 * insufficient. Start with zeroed pages. Server publishes magic last
 * (release), client acquires magic before validating all immutable fields.
 * Server sets bit 0, one client claims bit 1 by CAS. Clear own bit on close.
 * Heartbeat counts completed server render calls. xrun_count counts write
 * overflows and capture underruns once per call. Short render polls are
 * normal. Both counters wrap modulo 2^32.
 * A crashed peer requires closing all views and recreating the section. */
typedef struct ASTRAL_ALIGNED AstralCounter {
    uint32_t value;
    uint8_t reserved[60];
} AstralCounter;

/* Positions are unsigned frame totals modulo 2^32. Used = write - read
 * (unsigned), always <= capacity. Index = (pos & (capacity - 1)) * 2.
 * Producer acquires read before reusing slots and releases write after
 * filling them. Consumer acquires write before copying and releases read
 * after copying. Never overwrite unread frames. Drop excess input and
 * silence missing output. Only complete frames count toward a request.
 * PCM is IEEE binary32, left then right. Rust accesses the same four-byte
 * slots as atomic bit patterns. No numeric conversion or normalization.
 * Render producer = driver/server, capture producer = application/client.
 * Explicit padding preserves natural alignment. Never byte-pack atomics. */
typedef struct ASTRAL_ALIGNED AstralShm {
    uint32_t magic, abi_version, sample_rate, channels, frame_capacity;
    uint8_t reserved[44];
    AstralCounter render_write_pos, render_read_pos;
    AstralCounter capture_write_pos, capture_read_pos;
    AstralCounter heartbeat, active_flags, xrun_count;
    float render_samples[ASTRAL_CAPACITY * ASTRAL_CHANNELS];
    float capture_samples[ASTRAL_CAPACITY * ASTRAL_CHANNELS];
} AstralShm;

#define ASTRAL_OFFSET(field, n) typedef char astral_offset_##field[(offsetof(AstralShm, field) == (n)) ? 1 : -1]
ASTRAL_OFFSET(magic, 0);
ASTRAL_OFFSET(abi_version, 4);
ASTRAL_OFFSET(sample_rate, 8);
ASTRAL_OFFSET(channels, 12);
ASTRAL_OFFSET(frame_capacity, 16);
ASTRAL_OFFSET(render_write_pos, 64);
ASTRAL_OFFSET(render_read_pos, 128);
ASTRAL_OFFSET(capture_write_pos, 192);
ASTRAL_OFFSET(capture_read_pos, 256);
ASTRAL_OFFSET(heartbeat, 320);
ASTRAL_OFFSET(active_flags, 384);
ASTRAL_OFFSET(xrun_count, 448);
ASTRAL_OFFSET(render_samples, 512);
ASTRAL_OFFSET(capture_samples, 33280);
typedef char astral_size_check[(sizeof(AstralShm) == 66048) ? 1 : -1];
#undef ASTRAL_OFFSET
#undef ASTRAL_ALIGNED
#endif

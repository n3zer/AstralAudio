// Standalone user-mode test. No driver, section or audio device required.
#define ASTRAL_TEST
#include "astral_bridge.cpp"
#include <assert.h>
#include <initializer_list>

static AstralShmV2 pool;
static auto& mapping = pool.slots[0];

int main()
{
    uint32_t startup = 0;
    float output[4] = {1, 2, 3, 4};
    auto bytes = reinterpret_cast<uint8_t*>(output);
    read_capture_frames(0, bytes, 2, 0, 2, startup);
    assert(output[0] == 0 && output[3] == 0);
    shared = &pool;
    mapping.command.value = mapping.render_ack.value = mapping.capture_ack.value = 3;
    pool.pool_flags = ASTRAL_SERVER;
    mapping.capture_write_pos.value = 1;
    mapping.capture_samples[0] = 1;
    read_capture_frames(0, bytes, 2, 0, 2, startup);
    assert(output[0] == 0 && mapping.capture_read_pos.value == 0);
    write_render_frames(0, bytes, 2, 0);
    assert(mapping.render_write_pos.value == 0 && mapping.heartbeat.value == 1);

    pool.pool_flags |= ASTRAL_CLIENT;
    mapping.capture_samples[1] = -0.5f;
    read_capture_frames(0, bytes, 2, 0, 2, startup);
    assert(output[0] == 1 && output[1] == -0.5f && output[2] == 0 && output[3] == 0);
    assert(mapping.xrun_count.value == 1);
    mapping.render_write_pos.value = mapping.render_read_pos.value = UINT32_MAX;
    write_render_frames(0, bytes, 2, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.render_samples[8191] == -0.5f);
    mapping.render_read_pos.value = 1 - ASTRAL_CAPACITY;
    write_render_frames(0, bytes, 2, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.xrun_count.value == 2);
    mapping.render_read_pos.value = 2;
    write_render_frames(0, bytes, 1, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.xrun_count.value == 3);
    mapping.capture_write_pos.value = 0;
    read_capture_frames(0, bytes, 2, 0, 2, startup);
    assert(output[0] == 0 && mapping.capture_read_pos.value == 1);
    mapping.capture_read_pos.value = UINT32_MAX;
    mapping.capture_samples[8191] = 0.25f;
    read_capture_frames(0, bytes, 1, 0, 2, startup);
    assert(output[1] == 0.25f && mapping.capture_read_pos.value == 0);

    for (unsigned bits = 16; bits <= 32; bits += 8) {
        uint8_t pcm[8] = {};
        const unsigned width = bits / 8;
        pcm[width - 1] = 0x80;
        pcm[2 * width - 1] = 0x40;
        mapping.render_read_pos.value = mapping.render_write_pos.value = 0;
        write_render_frames(0, pcm, 1, bits);
        assert(mapping.render_samples[0] == -1 && mapping.render_samples[1] == 0.5f);
        memcpy(mapping.capture_samples, mapping.render_samples, 8);
        mapping.capture_write_pos.value = 1;
        mapping.capture_read_pos.value = 0;
        uint8_t result[8] = {};
        read_capture_frames(0, result, 1, bits, 2, startup);
        assert(memcmp(pcm, result, width * 2) == 0);
        encode(result, bits, 0x40000000);
        assert(result[width - 1] == 0x7f && result[0] == 0xff);
        encode(result, bits, 0x7fc00000);
        assert(result[width - 1] == 0 && result[0] == 0);
    }
    auto& second = pool.slots[1];
    second.command.value = 3;
    second.capture_write_pos.value = 4;
    second.render_write_pos.value = 9;
    read_capture_frames(1, bytes, 2, 0, 2, startup);
    assert(second.capture_ack.value == 3 && second.render_ack.value == 0);
    assert(second.capture_read_pos.value == 4 && output[0] == 0);
    write_render_frames(1, bytes, 2, 0);
    assert(second.render_ack.value == 3 && second.render_write_pos.value == 2);
    second.command.value = 4;
    write_render_frames(1, bytes, 2, 0);
    read_capture_frames(1, bytes, 2, 0, 2, startup);
    second.capture_write_pos.value = 8;
    read_capture_frames(1, bytes, 2, 0, 2, startup);
    assert(second.capture_read_pos.value == 8 && second.render_write_pos.value == 0);
    second.command.value = 7;
    second.capture_write_pos.value = 9;
    read_capture_frames(1, bytes, 2, 0, 2, startup);
    assert(second.capture_read_pos.value == 9 && second.xrun_count.value == 0);
    second.command.value = 11;
    read_capture_frames(1, bytes, 1, 0, 2, startup);
    read_capture_frames(1, bytes, 1, 0, 2, startup);
    assert(second.xrun_count.value == 0 && startup == 0);
    read_capture_frames(1, bytes, 1, 0, 2, startup);
    assert(second.xrun_count.value == 1);
    for (uint32_t id : {8u, UINT32_MAX}) {
        output[0] = 1;
        write_render_frames(id, bytes, 2, 0);
        read_capture_frames(id, bytes, 2, 0, 2, startup);
        assert(output[0] == 0);
    }
    for (uint32_t i = 2; i < ASTRAL_CABLE_COUNT; ++i) {
        write_render_frames(i, bytes, 2, 0);
        read_capture_frames(i, bytes, 2, 0, 2, startup);
        assert(pool.slots[i].active_flags.value == (ASTRAL_RENDER_ACTIVE | ASTRAL_CAPTURE_ACTIVE));
    }
    // Simulate a crash with unconsumed audio in both directions.
    pool.owner_pid = 42;
    mapping.command.value = mapping.capture_ack.value = mapping.render_ack.value = 7;
    mapping.capture_read_pos.value = mapping.render_read_pos.value = 0;
    mapping.capture_write_pos.value = mapping.render_write_pos.value = 1;
    mapping.capture_samples[0] = 1;
    ReleaseExitedOwner(43);
    assert(pool.owner_pid == 42 && pool.pool_flags == 3 && mapping.command.value == 7);
    ReleaseExitedOwner(42);
    assert(pool.owner_pid == 0 && pool.pool_flags == ASTRAL_SERVER);
    for (auto& slot : pool.slots) assert(!(slot.command.value & ASTRAL_ENABLED));
    assert(mapping.command.value == 8);
    pool.owner_pid = 43;
    pool.pool_flags |= ASTRAL_CLIENT;
    mapping.command.value = 11;
    ReleaseExitedOwner(42);
    assert(pool.owner_pid == 43 && mapping.command.value == 11);
    output[0] = 1;
    read_capture_frames(0, bytes, 2, 0, 2, startup);
    assert(output[0] == 0 && mapping.capture_read_pos.value == 1);
    write_render_frames(0, bytes, 0, 0);
    assert(mapping.render_write_pos.value == 0 && mapping.render_ack.value == 11);
    return 0;
}

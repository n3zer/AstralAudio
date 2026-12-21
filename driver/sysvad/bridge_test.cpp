// Standalone user-mode test. No driver, section or audio device required.
#define ASTRAL_TEST
#include "astral_bridge.cpp"
#include <assert.h>

static AstralShm mapping;

int main()
{
    float output[4] = {1, 2, 3, 4};
    auto bytes = reinterpret_cast<uint8_t*>(output);
    read_capture_frames(bytes, 2, 0);
    assert(output[0] == 0 && output[3] == 0);
    shared = &mapping;
    mapping.active_flags.value = ASTRAL_SERVER;
    mapping.capture_write_pos.value = 1;
    mapping.capture_samples[0] = 1;
    read_capture_frames(bytes, 2, 0);
    assert(output[0] == 0 && mapping.capture_read_pos.value == 0);
    write_render_frames(bytes, 2, 0);
    assert(mapping.render_write_pos.value == 0 && mapping.heartbeat.value == 1);

    mapping.active_flags.value |= ASTRAL_CLIENT;
    mapping.capture_samples[1] = -0.5f;
    read_capture_frames(bytes, 2, 0);
    assert(output[0] == 1 && output[1] == -0.5f && output[2] == 0 && output[3] == 0);
    assert(mapping.xrun_count.value == 1);
    mapping.render_write_pos.value = mapping.render_read_pos.value = UINT32_MAX;
    write_render_frames(bytes, 2, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.render_samples[8191] == -0.5f);
    mapping.render_read_pos.value = 1 - ASTRAL_CAPACITY;
    write_render_frames(bytes, 2, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.xrun_count.value == 2);
    mapping.render_read_pos.value = 2;
    write_render_frames(bytes, 1, 0);
    assert(mapping.render_write_pos.value == 1 && mapping.xrun_count.value == 3);
    mapping.capture_write_pos.value = 0;
    read_capture_frames(bytes, 2, 0);
    assert(output[0] == 0 && mapping.capture_read_pos.value == 1);
    mapping.capture_read_pos.value = UINT32_MAX;
    mapping.capture_samples[8191] = 0.25f;
    read_capture_frames(bytes, 1, 0);
    assert(output[1] == 0.25f && mapping.capture_read_pos.value == 0);

    for (unsigned bits = 16; bits <= 32; bits += 8) {
        uint8_t pcm[8] = {};
        const unsigned width = bits / 8;
        pcm[width - 1] = 0x80;
        pcm[2 * width - 1] = 0x40;
        mapping.render_read_pos.value = mapping.render_write_pos.value = 0;
        write_render_frames(pcm, 1, bits);
        assert(mapping.render_samples[0] == -1 && mapping.render_samples[1] == 0.5f);
        memcpy(mapping.capture_samples, mapping.render_samples, 8);
        mapping.capture_write_pos.value = 1;
        mapping.capture_read_pos.value = 0;
        uint8_t result[8] = {};
        read_capture_frames(result, 1, bits);
        assert(memcmp(pcm, result, width * 2) == 0);
        encode(result, bits, 0x40000000);
        assert(result[width - 1] == 0x7f && result[0] == 0xff);
        encode(result, bits, 0x7fc00000);
        assert(result[width - 1] == 0 && result[0] == 0);
    }
    return 0;
}

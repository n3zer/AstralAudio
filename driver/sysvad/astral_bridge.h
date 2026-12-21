#pragma once
#include "../shared/astral_shm.h"

#ifndef ASTRAL_TEST
NTSTATUS AstralStart();
void AstralStop();
#endif

// Zero selects native IEEE float. Otherwise the width is packed signed PCM.
void write_render_frames(const uint8_t* data, uint32_t frames, unsigned pcmBits);
void read_capture_frames(uint8_t* data, uint32_t frames, unsigned pcmBits);

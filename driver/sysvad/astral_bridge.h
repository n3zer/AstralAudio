#pragma once
#include "../shared/astral_shm.h"

#ifndef ASTRAL_TEST
NTSTATUS AstralStart();
void AstralStop();
#endif

// Zero selects native IEEE float. Otherwise the width is packed signed PCM.
void write_render_frames(uint32_t cable, const uint8_t* data, uint32_t frames, unsigned pcmBits);
void read_capture_frames(uint32_t cable, uint8_t* data, uint32_t frames, unsigned pcmBits,
                         uint32_t periodFrames, uint32_t& startupRemaining);

#pragma once
// The WDK kernel CRT lacks stdint.h. Keep the shared ABI independent of the user CRT.
#include <basetsd.h>
typedef UINT8 uint8_t;
typedef UINT32 uint32_t;
typedef INT32 int32_t;

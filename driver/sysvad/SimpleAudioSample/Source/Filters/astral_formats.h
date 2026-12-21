#pragma once

// Both pins share one format table. Each PCM width has
// its own exact range to avoid advertising unsupported intermediate widths.
#define ASTRAL_AUDIO_TYPE(subtype) STATICGUIDOF(KSDATAFORMAT_TYPE_AUDIO), \
    STATIC_KSDATAFORMAT_SUBTYPE_##subtype, STATICGUIDOF(KSDATAFORMAT_SPECIFIER_WAVEFORMATEX)
#define ASTRAL_FORMAT(subtype, bits, mask) \
    { { sizeof(KSDATAFORMAT_WAVEFORMATEXTENSIBLE), 0, 0, 0, ASTRAL_AUDIO_TYPE(subtype) }, \
      { { WAVE_FORMAT_EXTENSIBLE, 2, 48000, 48000 * (bits / 4), bits / 4, bits, \
          sizeof(WAVEFORMATEXTENSIBLE) - sizeof(WAVEFORMATEX) }, \
        bits, mask, STATIC_KSDATAFORMAT_SUBTYPE_##subtype } }

static KSDATAFORMAT_WAVEFORMATEXTENSIBLE AstralFormats[] =
{
    ASTRAL_FORMAT(IEEE_FLOAT, 32, KSAUDIO_SPEAKER_STEREO),
    ASTRAL_FORMAT(PCM, 16, KSAUDIO_SPEAKER_STEREO),
    ASTRAL_FORMAT(PCM, 24, KSAUDIO_SPEAKER_STEREO),
    ASTRAL_FORMAT(PCM, 32, KSAUDIO_SPEAKER_STEREO)
};

static KSDATAFORMAT_WAVEFORMATEXTENSIBLE MicArrayPreferredFormat = ASTRAL_FORMAT(PCM, 16, 0);

#define ASTRAL_RANGE(subtype, bits) \
    { { sizeof(KSDATARANGE_AUDIO), KSDATARANGE_ATTRIBUTES, 0, 0, ASTRAL_AUDIO_TYPE(subtype) }, \
      2, bits, bits, 48000, 48000 }

static KSDATARANGE_AUDIO AstralAudioRanges[] =
{
    ASTRAL_RANGE(IEEE_FLOAT, 32),
    ASTRAL_RANGE(PCM, 16),
    ASTRAL_RANGE(PCM, 24),
    ASTRAL_RANGE(PCM, 32)
};

static PKSDATARANGE AstralRanges[] =
{
    PKSDATARANGE(&AstralAudioRanges[0]), PKSDATARANGE(&PinDataRangeAttributeList),
    PKSDATARANGE(&AstralAudioRanges[1]), PKSDATARANGE(&PinDataRangeAttributeList),
    PKSDATARANGE(&AstralAudioRanges[2]), PKSDATARANGE(&PinDataRangeAttributeList),
    PKSDATARANGE(&AstralAudioRanges[3]), PKSDATARANGE(&PinDataRangeAttributeList)
};

#undef ASTRAL_RANGE
#undef ASTRAL_FORMAT
#undef ASTRAL_AUDIO_TYPE

/*++

Copyright (c) Microsoft Corporation All Rights Reserved

Module Name:

    minipairs.h

Abstract:

    Local audio endpoint filter definitions.
--*/

#ifndef _SIMPLEAUDIOSAMPLE_MINIPAIRS_H_
#define _SIMPLEAUDIOSAMPLE_MINIPAIRS_H_

#include "speakertopo.h"
#include "speakertoptable.h"
#include "speakerwavtable.h"

#include "micarraytopo.h"
#include "micarray1toptable.h"
#include "micarraywavtable.h"


NTSTATUS
CreateMiniportWaveRTSimpleAudioSample
(
    _Out_       PUNKNOWN *,
    _In_        REFCLSID,
    _In_opt_    PUNKNOWN,
    _In_        POOL_FLAGS,
    _In_        PUNKNOWN,
    _In_opt_    PVOID,
    _In_        PENDPOINT_MINIPAIR
);

NTSTATUS
CreateMiniportTopologySimpleAudioSample
(
    _Out_       PUNKNOWN *,
    _In_        REFCLSID,
    _In_opt_    PUNKNOWN,
    _In_        POOL_FLAGS,
    _In_        PUNKNOWN,
    _In_opt_    PVOID,
    _In_        PENDPOINT_MINIPAIR
);

//
// Render miniports.
//

/*********************************************************************
* Topology/Wave bridge connection for speaker (internal)             *
*                                                                    *
*              +------+                +------+                      *
*              | Wave |                | Topo |                      *
*              |      |                |      |                      *
* System   --->|0    1|--------------->|0    1|---> Line Out         *
*              |      |                |      |                      *
*              +------+                +------+                      *
*********************************************************************/
static
PHYSICALCONNECTIONTABLE SpeakerTopologyPhysicalConnections[] =
{
    {
        KSPIN_TOPO_WAVEOUT_SOURCE,  // TopologyIn
        KSPIN_WAVE_RENDER3_SOURCE,   // WaveOut
        CONNECTIONTYPE_WAVE_OUTPUT
    }
};

static
ENDPOINT_MINIPAIR SpeakerMiniports =
{
    eSpeakerDevice, 0,
    L"TopologySpeaker",                                     // make sure this or the template name matches with KSNAME_TopologySpeaker in the inf's [Strings] section
    NULL,                                                   // optional template name
    CreateMiniportTopologySimpleAudioSample,
    &SpeakerTopoMiniportFilterDescriptor,
    0, NULL,                                                // Interface properties
    L"WaveSpeaker",                                         // make sure this or the template name matches with KSNAME_WaveSpeaker in the inf's [Strings] section
    NULL,                                                   // optional template name
    CreateMiniportWaveRTSimpleAudioSample,
    &SpeakerWaveMiniportFilterDescriptor,
    0,                                                      // Interface properties
    NULL,
    SPEAKER_DEVICE_MAX_CHANNELS,
    SpeakerPinDeviceFormatsAndModes,
    SIZEOF_ARRAY(SpeakerPinDeviceFormatsAndModes),
    SpeakerTopologyPhysicalConnections,
    SIZEOF_ARRAY(SpeakerTopologyPhysicalConnections),
    ENDPOINT_NO_FLAGS,
};

//
// Capture miniports.
//

/*********************************************************************
* Topology/Wave bridge connection for mic array  1 (front)           *
*                                                                    *
*              +------+    +------+                                  *
*              | Topo |    | Wave |                                  *
*              |      |    |      |                                  *
*  Mic in  --->|0    1|===>|0    1|---> Capture Host Pin             *
*              |      |    |      |                                  *
*              +------+    +------+                                  *
*********************************************************************/
static
PHYSICALCONNECTIONTABLE MicArray1TopologyPhysicalConnections[] =
{
    {
        KSPIN_TOPO_BRIDGE,          // TopologyOut
        KSPIN_WAVE_BRIDGE,          // WaveIn
        CONNECTIONTYPE_TOPOLOGY_OUTPUT
    }
};

static
ENDPOINT_MINIPAIR MicArray1Miniports =
{
    eMicArrayDevice1, 0,
    L"TopologyMicArray1",                   // make sure this or the template name matches with KSNAME_TopologyMicArray1 in the inf's [Strings] section
    NULL,                                   // optional template name
    CreateMicArrayMiniportTopology,
    &MicArray1TopoMiniportFilterDescriptor,
    0, NULL,                                // Interface properties
    L"WaveMicArray1",                       // make sure this or the tempalte name matches with KSNAME_WaveMicArray1 in the inf's [Strings] section
    NULL,                                   // optional template name
    CreateMiniportWaveRTSimpleAudioSample,
    &MicArrayWaveMiniportFilterDescriptor,
    0,                                      // Interface properties
    NULL,
    MICARRAY_DEVICE_MAX_CHANNELS,
    MicArrayPinDeviceFormatsAndModes,
    SIZEOF_ARRAY(MicArrayPinDeviceFormatsAndModes),
    MicArray1TopologyPhysicalConnections,
    SIZEOF_ARRAY(MicArray1TopologyPhysicalConnections),
    ENDPOINT_NO_FLAGS,
};


//=============================================================================
//
// Windows can override custom pin names for the standard speaker category.
// Expose virtual line outputs and keep the descriptors alive for PortCls.

struct CableNames
{
    PWSTR renderTopo, renderWave, captureTopo, captureWave;
};

static const CableNames extraCables[] =
{
    {L"TopologySpeaker2", L"WaveSpeaker2", L"TopologyMicArray2", L"WaveMicArray2"},
    {L"TopologySpeaker3", L"WaveSpeaker3", L"TopologyMicArray3", L"WaveMicArray3"},
    {L"TopologySpeaker4", L"WaveSpeaker4", L"TopologyMicArray4", L"WaveMicArray4"},
    {L"TopologySpeaker5", L"WaveSpeaker5", L"TopologyMicArray5", L"WaveMicArray5"},
    {L"TopologySpeaker6", L"WaveSpeaker6", L"TopologyMicArray6", L"WaveMicArray6"},
    {L"TopologySpeaker7", L"WaveSpeaker7", L"TopologyMicArray7", L"WaveMicArray7"},
    {L"TopologySpeaker8", L"WaveSpeaker8", L"TopologyMicArray8", L"WaveMicArray8"},
};

static PENDPOINT_MINIPAIR g_RenderEndpoints[1 + SIZEOF_ARRAY(extraCables)] = { &SpeakerMiniports };
static PENDPOINT_MINIPAIR g_CaptureEndpoints[1 + SIZEOF_ARRAY(extraCables)] = { &MicArray1Miniports };

static void InitializeCableEndpoints()
{
    static const GUID speaker1 = {0x6ae81ff5, 0x203e, 0x4fe1, {0x88,0xaa,0xf2,0xd5,0x77,0x75,0xcd,0x4a}};
    auto& line = SpeakerTopoMiniportPins[KSPIN_TOPO_LINEOUT_DEST].KsPinDescriptor;
    line.Name = &speaker1;
    line.Category = &KSNODETYPE_LINE_CONNECTOR;

    static struct
    {
        GUID speaker, mic;
        ENDPOINT_MINIPAIR render, capture;
        PCFILTER_DESCRIPTOR renderTopo, captureTopo;
        PCPIN_DESCRIPTOR renderPins[SIZEOF_ARRAY(SpeakerTopoMiniportPins)];
        PCPIN_DESCRIPTOR capturePins[SIZEOF_ARRAY(MicArray1TopoMiniportPins)];
    } cables[SIZEOF_ARRAY(extraCables)];

    for (ULONG i = 0; i < SIZEOF_ARRAY(extraCables); ++i)
    {
        auto& c = cables[i];
        const auto& names = extraCables[i];
        // MediaCategories in AstralAudioVad.inx assigns consecutive GUID pairs.
        c.speaker = c.mic = speaker1;
        c.speaker.Data1 += 2 * i + 1;
        c.mic.Data1 += 2 * i + 2;

        RtlCopyMemory(c.renderPins, SpeakerTopoMiniportPins, sizeof(c.renderPins));
        c.renderPins[KSPIN_TOPO_LINEOUT_DEST].KsPinDescriptor.Name = &c.speaker;
        c.renderTopo = SpeakerTopoMiniportFilterDescriptor;
        c.renderTopo.Pins = c.renderPins;
        c.render = SpeakerMiniports;
        c.render.CableIndex = i + 1;
        c.render.TopoName = names.renderTopo;
        c.render.WaveName = names.renderWave;
        c.render.TopoDescriptor = &c.renderTopo;
        g_RenderEndpoints[i + 1] = &c.render;

        RtlCopyMemory(c.capturePins, MicArray1TopoMiniportPins, sizeof(c.capturePins));
        c.capturePins[KSPIN_TOPO_MIC_ELEMENTS].KsPinDescriptor.Name = &c.mic;
        c.captureTopo = MicArray1TopoMiniportFilterDescriptor;
        c.captureTopo.Pins = c.capturePins;
        c.capture = MicArray1Miniports;
        c.capture.CableIndex = i + 1;
        c.capture.TopoName = names.captureTopo;
        c.capture.WaveName = names.captureWave;
        c.capture.TopoDescriptor = &c.captureTopo;
        g_CaptureEndpoints[i + 1] = &c.capture;
    }
}

#define g_cRenderEndpoints  (SIZEOF_ARRAY(g_RenderEndpoints))
#define g_cCaptureEndpoints (SIZEOF_ARRAY(g_CaptureEndpoints))

//=============================================================================
//
// Total miniports = # endpoints * 2 (topology + wave).
//
#define g_MaxMiniports  ((g_cRenderEndpoints + g_cCaptureEndpoints) * 2)

#endif // _SIMPLEAUDIOSAMPLE_MINIPAIRS_H_

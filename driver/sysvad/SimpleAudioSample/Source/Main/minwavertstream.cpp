#include "definitions.h"
#include <limits.h>
#include <ntstrsafe.h>
#include <ks.h>
#include "endpoints.h"
#include "minwavert.h"
#include "minwavertstream.h"
#include "../../../astral_bridge.h"
#define MINWAVERTSTREAM_POOLTAG 'SRWM'

#pragma warning (disable : 4127)

//=============================================================================
// CMiniportWaveRTStream
//=============================================================================

//=============================================================================
#pragma code_seg("PAGE")
CMiniportWaveRTStream::~CMiniportWaveRTStream
(
    void
)
/*++

Routine Description:

  Destructor for wavertstream

Arguments:

Return Value:

  NT status code.

--*/
{
    PAGED_CODE();
    // Drain the callback before releasing the miniport or the negotiated format.
    if (m_pNotificationTimer) ExDeleteTimer(m_pNotificationTimer, TRUE, TRUE, NULL);
    if (m_captureProvider) EtwUnregister(m_captureProvider);
    if (NULL != m_pMiniport)
    {

        if (m_bUnregisterStream)
        {
            m_pMiniport->StreamClosed(m_ulPin, this);
            m_bUnregisterStream = FALSE;
        }

        m_pMiniport->Release();
        m_pMiniport = NULL;
    }

    if (m_pbMuted)
    {
        ExFreePoolWithTag( m_pbMuted, MINWAVERTSTREAM_POOLTAG );
        m_pbMuted = NULL;
    }

    if (m_plVolumeLevel)
    {
        ExFreePoolWithTag( m_plVolumeLevel, MINWAVERTSTREAM_POOLTAG );
        m_plVolumeLevel = NULL;
    }

    if (m_plPeakMeter)
    {
        ExFreePoolWithTag( m_plPeakMeter, MINWAVERTSTREAM_POOLTAG );
        m_plPeakMeter = NULL;
    }

    if (m_pWfExt)
    {
        ExFreePoolWithTag( m_pWfExt, MINWAVERTSTREAM_POOLTAG );
        m_pWfExt = NULL;
    }


    DPF_ENTER(("[CMiniportWaveRTStream::~CMiniportWaveRTStream]"));
} // ~CMiniportWaveRTStream

//=============================================================================
#pragma code_seg("PAGE")

NTSTATUS
CMiniportWaveRTStream::Init
(
    _In_ PCMiniportWaveRT           Miniport_,
    _In_ PPORTWAVERTSTREAM          PortStream_,
    _In_ ULONG                      Pin_,
    _In_ BOOLEAN                    Capture_,
    _In_ PKSDATAFORMAT              DataFormat_,
    _In_ GUID                       SignalProcessingMode
)
/*++

Routine Description:

  Initializes the stream object.

Arguments:

  Miniport_ -

  Pin_ -

  DataFormat -

  SignalProcessingMode - The driver uses the signalProcessingMode to configure
    driver and/or hardware specific signal processing to be applied to this new
    stream.

Return Value:

  NT status code.

--*/
{
    PAGED_CODE();

    PWAVEFORMATEX pWfEx = NULL;
    NTSTATUS ntStatus = STATUS_SUCCESS;

    m_pMiniport = NULL;
    m_ulPin = 0;
    m_bUnregisterStream = FALSE;
    m_bCapture = FALSE;
    m_ulDmaBufferSize = 0;
    m_pDmaBuffer = NULL;
    m_ulNotificationsPerBuffer = 0;
    m_KsState = KSSTATE_STOP;
    m_llPacketCounter = 0;
    m_ullPlayPosition = 0;
    m_ullWritePosition = 0;
    m_ullDmaTimeStamp = 0;
    m_hnsElapsedTimeCarryForward = 0;
    m_ullLastDPCTimeStamp = 0;
    m_hnsDPCTimeCarryForward = 0;
    m_ulDmaMovementRate = 0;
    m_bLfxEnabled = FALSE;
    m_pbMuted = NULL;
    m_plVolumeLevel = NULL;
    m_plPeakMeter = NULL;
    m_pWfExt = NULL;
    m_ullLinearPosition = 0;
    m_ullPresentationPosition = 0;
    m_ulContentId = 0;
    m_ulCurrentWritePosition = 0;
    m_ulLastOsReadPacket = ULONG_MAX;
    m_ulLastOsWritePacket = ULONG_MAX;
    m_SignalProcessingMode = SignalProcessingMode;
    m_bEoSReceived = FALSE;
    m_bLastBufferRendered = FALSE;

    m_copyProtected = FALSE;

    m_pPortStream = PortStream_;
    InitializeListHead(&m_NotificationList);
    m_ulNotificationIntervalMs = 0;

    m_positionBusy = 0;

    m_pNotificationTimer = ExAllocateTimer(
         TimerNotifyRT,
         this,
         EX_TIMER_HIGH_RESOLUTION
    );
    if (!m_pNotificationTimer)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    pWfEx = GetWaveFormatEx(DataFormat_);
    if (NULL == pWfEx)
    {
        return STATUS_UNSUCCESSFUL;
    }
    const bool isFloat = IsEqualGUID(DataFormat_->SubFormat, KSDATAFORMAT_SUBTYPE_IEEE_FLOAT);
    const unsigned bits = pWfEx->wBitsPerSample;
    if (pWfEx->nChannels != ASTRAL_CHANNELS || pWfEx->nSamplesPerSec != ASTRAL_SAMPLE_RATE ||
        (isFloat ? bits != 32 : (bits != 16 && bits != 24 && bits != 32)) ||
        pWfEx->nBlockAlign != bits / 4 ||
        pWfEx->nAvgBytesPerSec != ASTRAL_SAMPLE_RATE * pWfEx->nBlockAlign)
        return STATUS_NO_MATCH;
    m_pcmBits = isFloat ? 0 : bits;
    DbgPrintEx(DPFLTR_IHVDRIVER_ID, DPFLTR_INFO_LEVEL,
               "AstralAudio: %s 48000 Hz stereo %u-bit %s\n",
               Capture_ ? "capture" : "render", bits, isFloat ? "float" : "PCM");

    m_pMiniport = reinterpret_cast<CMiniportWaveRT*>(Miniport_);
    if (m_pMiniport == NULL)
    {
        return STATUS_INVALID_PARAMETER;
    }
    m_pMiniport->AddRef();
    m_CableIndex = m_pMiniport->m_CableIndex;
    if (!NT_SUCCESS(ntStatus))
    {
        return ntStatus;
    }
    m_ulPin = Pin_;
    m_bCapture = Capture_;
    m_ulDmaMovementRate = pWfEx->nAvgBytesPerSec;

    m_pWfExt = (PWAVEFORMATEXTENSIBLE)ExAllocatePool2(POOL_FLAG_NON_PAGED, sizeof(WAVEFORMATEX) + pWfEx->cbSize, MINWAVERTSTREAM_POOLTAG);
    if (m_pWfExt == NULL)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    RtlCopyMemory(m_pWfExt, pWfEx, sizeof(WAVEFORMATEX) + pWfEx->cbSize);

    m_pbMuted = (PBOOL)ExAllocatePool2(POOL_FLAG_NON_PAGED, m_pWfExt->Format.nChannels * sizeof(BOOL), MINWAVERTSTREAM_POOLTAG);
    if (m_pbMuted == NULL)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    m_plVolumeLevel = (PLONG)ExAllocatePool2(POOL_FLAG_NON_PAGED, m_pWfExt->Format.nChannels * sizeof(LONG), MINWAVERTSTREAM_POOLTAG);
    if (m_plVolumeLevel == NULL)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    m_plPeakMeter = (PLONG)ExAllocatePool2(POOL_FLAG_NON_PAGED, m_pWfExt->Format.nChannels * sizeof(LONG), MINWAVERTSTREAM_POOLTAG);
    if (m_plPeakMeter == NULL)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    //
    // Register this stream.
    //
    ntStatus = m_pMiniport->StreamCreated(m_ulPin, this);
    if (NT_SUCCESS(ntStatus))
    {
        m_bUnregisterStream = TRUE;
        if (m_bCapture)
        {
            static const GUID provider =
                { 0x7c142ef1, 0x85ad, 0x4862, { 0xa0, 0x8d, 0x73, 0xc2, 0x1d, 0xc8, 0x41, 0x67 } };
            if (!NT_SUCCESS(EtwRegister(&provider, nullptr, nullptr, &m_captureProvider)))
                m_captureProvider = 0;
        }
    }

    return ntStatus;
} // Init

//=============================================================================
#pragma code_seg("PAGE")
STDMETHODIMP_(NTSTATUS)
CMiniportWaveRTStream::NonDelegatingQueryInterface
(
    _In_ REFIID  Interface,
    _COM_Outptr_ PVOID * Object
)
/*++

Routine Description:

  QueryInterface

Arguments:

  Interface - GUID

  Object - interface pointer to be returned

Return Value:

  NT status code.

--*/
{
    PAGED_CODE();

    ASSERT(Object);

    if (IsEqualGUIDAligned(Interface, IID_IUnknown))
    {
        *Object = PVOID(PUNKNOWN(PMINIPORTWAVERTSTREAM(this)));
    }
    else if (IsEqualGUIDAligned(Interface, IID_IMiniportWaveRTStream))
    {
        *Object = PVOID(PMINIPORTWAVERTSTREAM(this));
    }
    else if (IsEqualGUIDAligned(Interface, IID_IMiniportWaveRTStreamNotification))
    {
        *Object = PVOID(PMINIPORTWAVERTSTREAMNOTIFICATION(this));
    }
    else if (IsEqualGUIDAligned(Interface, IID_IMiniportWaveRTInputStream) && (this->m_bCapture))
    {
        // This interface is supported only on capture streams
        *Object = PVOID(PMINIPORTWAVERTINPUTSTREAM(this));
    }
    else if (IsEqualGUIDAligned(Interface, IID_IMiniportWaveRTOutputStream))
    {
        // This interface is supported only on host render streams
        *Object = PVOID(PMINIPORTWAVERTOUTPUTSTREAM(this));
    }
    else if (IsEqualGUIDAligned(Interface, IID_IDrmAudioStream))
    {
        *Object = (PVOID)(IDrmAudioStream*)this;
    }
    else
    {
        *Object = NULL;
    }

    if (*Object)
    {
        PUNKNOWN(*Object)->AddRef();
        return STATUS_SUCCESS;
    }

    return STATUS_INVALID_PARAMETER;
} // NonDelegatingQueryInterface

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::AllocateBufferWithNotification
(
    _In_    ULONG               NotificationCount_,
    _In_    ULONG               RequestedSize_,
    _Out_   PMDL                *AudioBufferMdl_,
    _Out_   ULONG               *ActualSize_,
    _Out_   ULONG               *OffsetFromFirstPage_,
    _Out_   MEMORY_CACHING_TYPE *CacheType_
)
{
    PAGED_CODE();

    ULONG ulBufferDurationMs = 0;

    if ( (0 == RequestedSize_) || (RequestedSize_ < m_pWfExt->Format.nBlockAlign) )
    {
        return STATUS_UNSUCCESSFUL;
    }

    if ((NotificationCount_ == 0) || (RequestedSize_ % NotificationCount_ != 0))
    {
        return STATUS_INVALID_PARAMETER;
    }

    const ULONG frame = m_pWfExt->Format.nBlockAlign;
    const ULONG frames = RequestedSize_ / frame;
    if (frames < NotificationCount_) return STATUS_INVALID_PARAMETER;
    RequestedSize_ = (frames - frames % NotificationCount_) * frame;

    PHYSICAL_ADDRESS highAddress;
    highAddress.HighPart = 0;
    highAddress.LowPart = MAXULONG;

    PMDL pBufferMdl = m_pPortStream->AllocatePagesForMdl (highAddress, RequestedSize_);

    if (NULL == pBufferMdl)
    {
        return STATUS_UNSUCCESSFUL;
    }

    // From MSDN:
    // "Since the Windows audio stack does not support a mechanism to express memory access
    //  alignment requirements for buffers, audio drivers must select a caching type for mapped
    //  memory buffers that does not impose platform-specific alignment requirements. In other
    //  words, the caching type used by the audio driver for mapped memory buffers, must not make
    //  assumptions about the memory alignment requirements for any specific platform.
    //
    //  This method maps the physical memory pages in the MDL into kernel-mode virtual memory.
    //  Typically, the miniport driver calls this method if it requires software access to the
    //  scatter-gather list for an audio buffer. In this case, the storage for the scatter-gather
    //  list must have been allocated by the IPortWaveRTStream::AllocatePagesForMdl or
    //  IPortWaveRTStream::AllocateContiguousPagesForMdl method.
    //
    //  A WaveRT miniport driver should not require software access to the audio buffer itself."
    //
    m_pDmaBuffer = (BYTE*)m_pPortStream->MapAllocatedPages(pBufferMdl, MmCached);
    if (!m_pDmaBuffer)
    {
        m_pPortStream->FreePagesFromMdl(pBufferMdl);
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    RtlZeroMemory(m_pDmaBuffer, RequestedSize_);
    m_ulNotificationsPerBuffer = NotificationCount_;
    m_ulDmaBufferSize = RequestedSize_;
    ulBufferDurationMs = (RequestedSize_ / frame) / 48;
    m_ulNotificationIntervalMs = max(1UL, ulBufferDurationMs / NotificationCount_);

    *AudioBufferMdl_ = pBufferMdl;
    *ActualSize_ = RequestedSize_;
    *OffsetFromFirstPage_ = 0;
    *CacheType_ = MmCached;

    return STATUS_SUCCESS;
}

//=============================================================================
#pragma code_seg("PAGE")
VOID CMiniportWaveRTStream::FreeBufferWithNotification
(
    _In_        PMDL    Mdl_,
    _In_        ULONG   Size_
)
{
    UNREFERENCED_PARAMETER(Size_);

    PAGED_CODE();

    if (Mdl_ != NULL)
    {
        if (m_pDmaBuffer != NULL)
        {
            m_pPortStream->UnmapAllocatedPages(m_pDmaBuffer, Mdl_);
            m_pDmaBuffer = NULL;
        }

        m_pPortStream->FreePagesFromMdl(Mdl_);
    }

    m_ulDmaBufferSize = 0;
    m_ulNotificationsPerBuffer = 0;

    return;
}

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::RegisterNotificationEvent
(
    _In_ PKEVENT NotificationEvent_
)
{
    UNREFERENCED_PARAMETER(NotificationEvent_);

    PAGED_CODE();

    NotificationListEntry *nleNew = (NotificationListEntry*)ExAllocatePool2(
        POOL_FLAG_NON_PAGED,
        sizeof(NotificationListEntry),
        MINWAVERTSTREAM_POOLTAG);
    if (NULL == nleNew)
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    nleNew->NotificationEvent = NotificationEvent_;

    if (InterlockedCompareExchange(&m_positionBusy, 1, 0))
    {
        ExFreePoolWithTag(nleNew, MINWAVERTSTREAM_POOLTAG);
        return STATUS_DEVICE_BUSY;
    }
    // Fail if the notification event already exists in our list.
    if (!IsListEmpty(&m_NotificationList))
    {
        PLIST_ENTRY leCurrent = m_NotificationList.Flink;
        while (leCurrent != &m_NotificationList)
        {
            NotificationListEntry* nleCurrent = CONTAINING_RECORD( leCurrent, NotificationListEntry, ListEntry);
            if (nleCurrent->NotificationEvent == NotificationEvent_)
            {
                InterlockedExchange(&m_positionBusy, 0);
                ExFreePoolWithTag( nleNew, MINWAVERTSTREAM_POOLTAG );
                return STATUS_UNSUCCESSFUL;
            }

            leCurrent = leCurrent->Flink;
        }
    }

    InsertTailList(&m_NotificationList, &(nleNew->ListEntry));
    InterlockedExchange(&m_positionBusy, 0);

    return STATUS_SUCCESS;
}

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::UnregisterNotificationEvent
(
    _In_ PKEVENT NotificationEvent_
)
{
    UNREFERENCED_PARAMETER(NotificationEvent_);

    PAGED_CODE();

    if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;
    if (!IsListEmpty(&m_NotificationList))
    {
        PLIST_ENTRY leCurrent = m_NotificationList.Flink;
        while (leCurrent != &m_NotificationList)
        {
            NotificationListEntry* nleCurrent = CONTAINING_RECORD( leCurrent, NotificationListEntry, ListEntry);
            if (nleCurrent->NotificationEvent == NotificationEvent_)
            {
                RemoveEntryList( leCurrent );
                InterlockedExchange(&m_positionBusy, 0);
                ExFreePoolWithTag( nleCurrent, MINWAVERTSTREAM_POOLTAG );
                return STATUS_SUCCESS;
            }

            leCurrent = leCurrent->Flink;
        }
    }

    InterlockedExchange(&m_positionBusy, 0);
    return STATUS_NOT_FOUND;
}


//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::GetClockRegister
(
    _Out_ PKSRTAUDIO_HWREGISTER Register_
)
{
    UNREFERENCED_PARAMETER(Register_);

    PAGED_CODE();

    return STATUS_NOT_IMPLEMENTED;
}

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::GetPositionRegister
(
    _Out_ PKSRTAUDIO_HWREGISTER Register_
)
{
    UNREFERENCED_PARAMETER(Register_);

    PAGED_CODE();

    return STATUS_NOT_IMPLEMENTED;
}

//=============================================================================
#pragma code_seg("PAGE")
VOID CMiniportWaveRTStream::GetHWLatency
(
    _Out_ PKSRTAUDIO_HWLATENCY  Latency_
)
{
    PAGED_CODE();

    ASSERT(Latency_);

    Latency_->ChipsetDelay = 0;
    Latency_->CodecDelay = 0;
    Latency_->FifoSize = 0;
}

//=============================================================================
#pragma code_seg("PAGE")
VOID CMiniportWaveRTStream::FreeAudioBuffer
(
_In_opt_    PMDL        Mdl_,
_In_        ULONG       Size_
)
{
    UNREFERENCED_PARAMETER(Size_);

    PAGED_CODE();

    if (Mdl_ != NULL)
    {
        if (m_pDmaBuffer != NULL)
        {
            m_pPortStream->UnmapAllocatedPages(m_pDmaBuffer, Mdl_);
            m_pDmaBuffer = NULL;
        }

        m_pPortStream->FreePagesFromMdl(Mdl_);
    }

    m_ulDmaBufferSize = 0;
    m_ulNotificationsPerBuffer = 0;
}

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::AllocateAudioBuffer
(
_In_    ULONG                   RequestedSize_,
_Out_   PMDL                   *AudioBufferMdl_,
_Out_   ULONG                  *ActualSize_,
_Out_   ULONG                  *OffsetFromFirstPage_,
_Out_   MEMORY_CACHING_TYPE    *CacheType_
)
{
    PAGED_CODE();

    if ((0 == RequestedSize_) || (RequestedSize_ < m_pWfExt->Format.nBlockAlign))
    {
        return STATUS_UNSUCCESSFUL;
    }

    RequestedSize_ -= RequestedSize_ % (m_pWfExt->Format.nBlockAlign);

    PHYSICAL_ADDRESS highAddress;
    highAddress.HighPart = 0;
    highAddress.LowPart = MAXULONG;

    PMDL pBufferMdl = m_pPortStream->AllocatePagesForMdl(highAddress, RequestedSize_);

    if (NULL == pBufferMdl)
    {
        return STATUS_UNSUCCESSFUL;
    }

    // From MSDN:
    // "Since the Windows audio stack does not support a mechanism to express memory access
    //  alignment requirements for buffers, audio drivers must select a caching type for mapped
    //  memory buffers that does not impose platform-specific alignment requirements. In other
    //  words, the caching type used by the audio driver for mapped memory buffers, must not make
    //  assumptions about the memory alignment requirements for any specific platform.
    //
    //  This method maps the physical memory pages in the MDL into kernel-mode virtual memory.
    //  Typically, the miniport driver calls this method if it requires software access to the
    //  scatter-gather list for an audio buffer. In this case, the storage for the scatter-gather
    //  list must have been allocated by the IPortWaveRTStream::AllocatePagesForMdl or
    //  IPortWaveRTStream::AllocateContiguousPagesForMdl method.
    //
    //  A WaveRT miniport driver should not require software access to the audio buffer itself."
    //
    m_pDmaBuffer = (BYTE*)m_pPortStream->MapAllocatedPages(pBufferMdl, MmCached);
    if (!m_pDmaBuffer)
    {
        m_pPortStream->FreePagesFromMdl(pBufferMdl);
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    RtlZeroMemory(m_pDmaBuffer, RequestedSize_);

    m_ulDmaBufferSize = RequestedSize_;
    m_ulNotificationsPerBuffer = 0;

    *AudioBufferMdl_ = pBufferMdl;
    *ActualSize_ = RequestedSize_;
    *OffsetFromFirstPage_ = 0;
    *CacheType_ = MmCached;

    return STATUS_SUCCESS;
}

//=============================================================================
#pragma code_seg()
NTSTATUS CMiniportWaveRTStream::GetPosition
(
    _Out_   KSAUDIO_POSITION    *Position_
)
{
    NTSTATUS ntStatus;

    if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;

    if (m_KsState == KSSTATE_RUN)
    {
        //
        // Get the current time and update position.
        //
        LARGE_INTEGER ilQPC = KeQueryPerformanceCounter(NULL);
        UpdatePosition(ilQPC);
    }

    Position_->PlayOffset = m_ullPlayPosition;
    Position_->WriteOffset = m_ullWritePosition;

    InterlockedExchange(&m_positionBusy, 0);

    ntStatus = STATUS_SUCCESS;

    return ntStatus;
}

//=============================================================================
// CMiniportWaveRTStream::GetReadPacket
//
//  Returns information about the next packet for the OS to read.
//
// Return value
//
//  Returns STATUS_DEVICE_NOT_READY if no new packets are available.
//
// IRQL - PASSIVE_LEVEL
//
// Remarks
//  Although called at passive level, this routine is non-paged code because
//  it is called in the streaming path where page faults should be avoided.
//
// ISSUE-2014/10/4 Will this work correctly across pause/play?
#pragma code_seg()
_IRQL_requires_max_(PASSIVE_LEVEL)
NTSTATUS CMiniportWaveRTStream::GetReadPacket
(
    _Out_ ULONG* PacketNumber,
    _Out_ DWORD* Flags,
    _Out_ ULONG64* PerformanceCounterValue,
    _Out_ BOOL* MoreData
)
{
    ULONG availablePacketNumber;
    ULONG droppedPackets;

    // The call must be from event driven mode
    if (m_ulNotificationsPerBuffer == 0)
    {
        return STATUS_NOT_SUPPORTED;
    }

    *Flags = 0;

    if (m_KsState < KSSTATE_PAUSE)
    {
        return STATUS_INVALID_DEVICE_STATE;
    }

    // Only another reader or STOP can own this claim. The notifier never takes it.
    if (InterlockedCompareExchange(&m_captureReader, 1, 0))
    {
        InterlockedExchange64(&m_captureStats.lastBusyRead, KeQueryPerformanceCounter(nullptr).QuadPart);
        InterlockedIncrement(&m_captureStats.busyReads);
        return STATUS_DEVICE_BUSY;
    }

    CapturePacket packet;
    LONGLONG generation;
    do
    {
        generation = ReadAcquire64(&m_captureGeneration);
        if (!(generation & 1))
        {
            InterlockedExchange(&m_captureReader, 0);
            return STATUS_DEVICE_NOT_READY;
        }

        const auto& slot = m_capturePackets[(generation >> 1) & 1];
        packet = { ReadNoFence64(&slot.counter), ReadNoFence64(&slot.startQpc),
                   ReadNoFence64(&slot.firstSignal), ReadULongNoFence(&slot.unpublished) };
        // Acknowledge only the generation copied. Retry only if a newer packet won.
    } while (InterlockedCompareExchange64(&m_captureGeneration, generation - 1, generation) != generation);

    availablePacketNumber = LODWORD(packet.counter - 1);
    droppedPackets = availablePacketNumber - m_ulLastOsReadPacket - 1;
    m_ulLastOsReadPacket = availablePacketNumber;

    auto& stats = m_captureStats;
    const LONGLONG wait = KeQueryPerformanceCounter(nullptr).QuadPart - packet.firstSignal;
    stats.maxReadTicks = max(stats.maxReadTicks, wait);
    stats.skipped += droppedPackets;
    stats.unpublished += packet.unpublished;
    if (droppedPackets && stats.gapCount < ARRAYSIZE(stats.gaps))
    {
        const LONGLONG busy = InterlockedCompareExchange64(&stats.lastBusyRead, 0, 0);
        stats.gaps[stats.gapCount++] = { availablePacketNumber, droppedPackets, packet.unpublished,
            wait, busy >= packet.firstSignal ? busy - packet.firstSignal : -1 };
    }
    InterlockedExchange(&m_captureReader, 0);

    *PacketNumber = availablePacketNumber;
    *PerformanceCounterValue = packet.startQpc;
    // No flags are defined yet
    *Flags = 0;

    // This sample does not internally buffer data so there is never more data
    // than revealed by the results from this routine.
    *MoreData = FALSE;

    return STATUS_SUCCESS;
}

#pragma code_seg()
_IRQL_requires_max_(PASSIVE_LEVEL)
NTSTATUS CMiniportWaveRTStream::SetWritePacket
(
    _In_ ULONG      PacketNumber,
    _In_ DWORD      Flags,
    _In_ ULONG      EosPacketLength
)
{
    UNREFERENCED_PARAMETER(EosPacketLength);
    NTSTATUS ntStatus;

    // The call must be from event driven mode
    if (m_ulNotificationsPerBuffer == 0)
    {
        return STATUS_NOT_SUPPORTED;
    }

    ULONG oldLastOsWritePacket = m_ulLastOsWritePacket;

    // This function should not be called once EoS has been set.
    if (m_bEoSReceived)
    {
        return STATUS_INVALID_DEVICE_STATE;
    }

    if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;
    // 1-based count of completed packets, 0-based packet number of current packet
    LONGLONG currentPacket = m_llPacketCounter;
    InterlockedExchange(&m_positionBusy, 0);

    // If not running, the current packet hasn't actually started transfering so OS should be writing
    // to the current packet. If running, then the current packing is already transfering to hardware
    // so the OS should write the packet after the current packet.
    ULONG expectedPacket = LODWORD(currentPacket);
    if (m_KsState == KSSTATE_RUN)
    {
        expectedPacket++;
    }

    // Check if OS PacketNumber is behind or too far ahead of current packet
    LONG deltaFromExpectedPacket = PacketNumber - expectedPacket;   // Modulo arithemetic
    if (deltaFromExpectedPacket < 0)
    {
        return STATUS_DATA_LATE_ERROR;
    }
    else if (deltaFromExpectedPacket > 0)
    {
        return STATUS_DATA_OVERRUN;
    }

    ULONG packetSize = (m_ulDmaBufferSize / m_ulNotificationsPerBuffer);
    ULONG packetIndex = PacketNumber % m_ulNotificationsPerBuffer;
    ULONG ulCurrentWritePosition = packetIndex * packetSize;

    // Check if EOS flag was passed
    if (Flags & KSSTREAM_HEADER_OPTIONSF_ENDOFSTREAM)
    {
        return STATUS_INVALID_PARAMETER;
    }
    else
    {

        // This function sets the current write position to the specified byte in the DMA buffer.
        // Will check if the write position is smaller than the DMA buffer size.
        // Will not return an error when the passed in parameter is 0.
        // Will also check if this function was called with the same write position(in event mode only)
        // Underruning will also be checked via timer mechanism
        if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;
        m_ulLastOsWritePacket = PacketNumber;
        ntStatus = SetCurrentWritePositionInternal(ulCurrentWritePosition);
        InterlockedExchange(&m_positionBusy, 0);
    }

    if (!NT_SUCCESS(ntStatus))
    {
        m_ulLastOsWritePacket = oldLastOsWritePacket;
    }

    return ntStatus;
}

//=============================================================================
#pragma code_seg()
_IRQL_requires_max_(PASSIVE_LEVEL)
NTSTATUS CMiniportWaveRTStream::GetOutputStreamPresentationPosition
(
    _Out_ KSAUDIO_PRESENTATION_POSITION *pPresentationPosition
)
{
    if (!pPresentationPosition) return STATUS_INVALID_PARAMETER;

    // The call must be from event driven mode
    if(m_ulNotificationsPerBuffer == 0)
    {
        return STATUS_NOT_SUPPORTED;
    }

    return GetPresentationPosition(pPresentationPosition);
}

//=============================================================================
#pragma code_seg()
_IRQL_requires_max_(PASSIVE_LEVEL)
NTSTATUS CMiniportWaveRTStream::GetPacketCount
(
    _Out_ ULONG *pPacketCount
)
{
    if (!pPacketCount) return STATUS_INVALID_PARAMETER;

    // The call must be from event driven mode
    if(m_ulNotificationsPerBuffer == 0)
    {
        return STATUS_NOT_SUPPORTED;
    }

    if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;

    if (m_KsState == KSSTATE_RUN)
    {
        // Get the current time and update simulated position.
        LARGE_INTEGER ilQPC = KeQueryPerformanceCounter(NULL);
        UpdatePosition(ilQPC);
    }

    *pPacketCount = LODWORD(m_llPacketCounter);
    InterlockedExchange(&m_positionBusy, 0);

    return STATUS_SUCCESS;
}

//linear and presentation positions
#pragma code_seg()
NTSTATUS CMiniportWaveRTStream::GetPositions(
    _Out_opt_  ULONGLONG* _pullLinearBufferPosition,
    _Out_opt_  ULONGLONG* _pullPresentationPosition,
    _Out_opt_  LARGE_INTEGER* _pliQPCTime
)
{

    NTSTATUS        ntStatus;
    LARGE_INTEGER   ilQPC;

    // Update *_pullLinearBufferPosition with the the number of bytes fetched from waveRT ever since a stream got set into RUN
    // state.
    // Once the stream is set to STOP state, any further read on this call would return zero.

    //
    // Get the current time and update position.
    //
    if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;
    ilQPC = KeQueryPerformanceCounter(NULL);
    if (m_KsState == KSSTATE_RUN)
    {
        UpdatePosition(ilQPC);
    }
    if (_pullLinearBufferPosition)
    {
        *_pullLinearBufferPosition = m_ullLinearPosition;
    }
    if (_pullPresentationPosition)
    {
        *_pullPresentationPosition = m_ullPresentationPosition;
    }
    InterlockedExchange(&m_positionBusy, 0);
    if (_pliQPCTime)
    {
        *_pliQPCTime = ilQPC;
    }

    ntStatus = STATUS_SUCCESS;

    return ntStatus;
}

NTSTATUS CMiniportWaveRTStream::GetPresentationPosition(_Out_  KSAUDIO_PRESENTATION_POSITION* _pPresentationPosition)
{
    if (!_pPresentationPosition) return STATUS_INVALID_PARAMETER;
    LARGE_INTEGER timeStamp;


    ULONGLONG ullLinearPosition = { 0 };
    ULONGLONG ullPresentationPosition = { 0 };
    NTSTATUS status = STATUS_SUCCESS;

    status = GetPositions(&ullLinearPosition, &ullPresentationPosition, &timeStamp);
    if (!NT_SUCCESS(status))
    {
        return status;
    }

    _pPresentationPosition->u64PositionInBlocks = ullPresentationPosition * m_pWfExt->Format.nSamplesPerSec / m_pWfExt->Format.nAvgBytesPerSec;
    _pPresentationPosition->u64QPCPosition = (UINT64)timeStamp.QuadPart;

    return STATUS_SUCCESS;
}

#pragma code_seg()
NTSTATUS CMiniportWaveRTStream::SetCurrentWritePositionInternal(_In_  ULONG _ulCurrentWritePosition)
{


    if (m_bEoSReceived)
    {
        return STATUS_INVALID_DEVICE_REQUEST;
    }

    if (_ulCurrentWritePosition > m_ulDmaBufferSize)
    {
        return STATUS_INVALID_DEVICE_REQUEST;
    }

    m_ulCurrentWritePosition = _ulCurrentWritePosition;

    return STATUS_SUCCESS;
}

//=============================================================================
#pragma code_seg()
void CMiniportWaveRTStream::ReportCaptureStats(const CaptureStats& stats, LONGLONG packets)
{
    if (!m_captureProvider || !packets || !m_ullPerformanceCounterFrequency.QuadPart) return;
    const auto us = [this](LONGLONG ticks) { return ticks * 1000000 / m_ullPerformanceCounterFrequency.QuadPart; };
    WCHAR text[256];
    if (NT_SUCCESS(RtlStringCchPrintfW(text, ARRAYSIZE(text),
        L"AstralCapture packets=%lld bytes=%lu notifications=%lu align=%u timerUs=%lld multi=%lu busy=%ld "
        L"readUs=%lld readBusy=%ld skipped=%lu unpublished=%lu",
        packets, m_ulDmaBufferSize, m_ulNotificationsPerBuffer, m_pWfExt->Format.nBlockAlign,
        us(stats.maxTimerTicks), stats.multiTimers, stats.busyTimers, us(stats.maxReadTicks),
        stats.busyReads, stats.skipped, stats.unpublished)))
        EtwWriteString(m_captureProvider, 4, 1, nullptr, text);

    for (ULONG i = 0; i < stats.gapCount; ++i)
    {
        const auto& gap = stats.gaps[i];
        if (NT_SUCCESS(RtlStringCchPrintfW(text, ARRAYSIZE(text),
            L"AstralGap packet=%lu skipped=%lu unpublished=%lu waitUs=%lld busyAfterSignalUs=%lld",
            gap.packet, gap.skipped, gap.unpublished, us(gap.waitTicks),
            gap.busyAfterSignal < 0 ? -1LL : us(gap.busyAfterSignal))))
            EtwWriteString(m_captureProvider, 4, 1, nullptr, text);
    }
}

NTSTATUS CMiniportWaveRTStream::SetState
(
    _In_    KSSTATE State_
)
{
    NTSTATUS        ntStatus        = STATUS_SUCCESS;

    // Spew an event for a pin state change request from portcls
    //Event type: eMINIPORT_PIN_STATE
    switch (State_)
    {
        case KSSTATE_STOP:
        {
            if (InterlockedCompareExchange(&m_positionBusy, 1, 0)) return STATUS_DEVICE_BUSY;
            CaptureStats snapshot;
            const LONGLONG packets = m_llPacketCounter;
            if (m_bCapture)
            {
                if (InterlockedCompareExchange(&m_captureReader, 1, 0))
                {
                    InterlockedExchange(&m_positionBusy, 0);
                    return STATUS_DEVICE_BUSY;
                }
                InterlockedExchange64(&m_captureGeneration, 0);
                m_ulLastOsReadPacket = ULONG_MAX;
                snapshot = m_captureStats;
                m_captureStats = {};
                InterlockedExchange(&m_captureReader, 0);
                m_hnsElapsedTimeCarryForward = 0;
                m_hnsDPCTimeCarryForward = 0;
            }
            m_llPacketCounter = 0;
            m_ullPlayPosition = 0;
            m_ullWritePosition = 0;
            m_ullLinearPosition = 0;
            m_ullPresentationPosition = 0;

            // Reset OS write position
            m_ulCurrentWritePosition = 0;
            m_ulLastOsWritePacket = ULONG_MAX;
            m_bEoSReceived = FALSE;
            m_bLastBufferRendered = FALSE;

            InterlockedExchange(&m_positionBusy, 0);

            if (m_bCapture) ReportCaptureStats(snapshot, packets);
            break;
        }

        case KSSTATE_ACQUIRE:
            if (m_KsState == KSSTATE_STOP)
            {
                // Acquire stream resources
            }
            break;

        case KSSTATE_PAUSE:

            if (m_KsState > KSSTATE_PAUSE)
            {
                //
                // Run -> Pause
                //

                // Pause DMA
                if (m_ulNotificationIntervalMs > 0)
                {
                    ExCancelTimer(m_pNotificationTimer, NULL);
                    KeFlushQueuedDpcs();

                    // If pin is transitioning from RUN, save the time since last buffer completion event was sent
                    // so if the pin goes to RUN state again we can send the buffer completion event at correct time.
                    if (m_ullLastDPCTimeStamp > 0)
                    {
                        LARGE_INTEGER qpc;
                        LARGE_INTEGER qpcFrequency;
                        LONGLONG  hnsCurrentTime;

                        qpc = KeQueryPerformanceCounter(&qpcFrequency);

                        // Convert ticks to 100ns units.
                        hnsCurrentTime = KSCONVERT_PERFORMANCE_TIME(m_ullPerformanceCounterFrequency.QuadPart, qpc);
                        m_hnsDPCTimeCarryForward = hnsCurrentTime - m_ullLastDPCTimeStamp + m_hnsDPCTimeCarryForward;
                    }
                }
            }
            // This call updates the linear buffer and presentation positions.
            GetPositions(NULL, NULL, NULL);
            break;

        case KSSTATE_RUN:
            if (m_bCapture) m_captureStats.lastTimer = 0;
            // Start DMA
            LARGE_INTEGER ullPerfCounterTemp;
            ullPerfCounterTemp = KeQueryPerformanceCounter(&m_ullPerformanceCounterFrequency);
            m_ullLastDPCTimeStamp = m_ullDmaTimeStamp = KSCONVERT_PERFORMANCE_TIME(m_ullPerformanceCounterFrequency.QuadPart, ullPerfCounterTemp);

            if (m_ulNotificationIntervalMs > 0)
            {
                // Set timer for 1 ms. This will cause DPC to run every 1 ms but driver will send out
                // notification events only after notification interval. This timer is used by Simple Audio Sample to
                // emulate hardware and send out notification event. Real hardware should not use this
                // timer to fire notification event as it will drain power if the timer is running at 1 msec.
                ExSetTimer
                (
                    m_pNotificationTimer,
                    (-1) * HNSTIME_PER_MILLISECOND,
                    HNSTIME_PER_MILLISECOND, // 1 ms
                    NULL
                 );

            }

            break;
    }

    m_KsState = State_;

    return ntStatus;
}

//=============================================================================
#pragma code_seg("PAGE")
NTSTATUS CMiniportWaveRTStream::SetFormat
(
    _In_    KSDATAFORMAT    *DataFormat_
)
{
    UNREFERENCED_PARAMETER(DataFormat_);

    PAGED_CODE();

    return STATUS_NOT_SUPPORTED;
}

#pragma code_seg()

//=============================================================================
#pragma code_seg()
static void SignalPackets(PLIST_ENTRY list)
{
    for (PLIST_ENTRY entry = list->Flink; entry != list; entry = entry->Flink)
    {
        auto notification = CONTAINING_RECORD(entry, NotificationListEntry, ListEntry);
        KeSetEvent(notification->NotificationEvent, 0, 0);
    }
}

void CMiniportWaveRTStream::PublishCapturePacket(ULONG packetBytes, LONGLONG previous)
{
    // Derive the first-sample timestamp while the DMA timeline is still exclusively ours.
    const ULONGLONG packetStart = (m_llPacketCounter - 1) * packetBytes;
    const ULONGLONG deltaHns = m_hnsElapsedTimeCarryForward +
        (m_ullLinearPosition - packetStart) * 10000000 / m_ulDmaMovementRate;
    const ULONGLONG startQpc = (m_ullDmaTimeStamp - deltaHns) *
        m_ullPerformanceCounterFrequency.QuadPart / 10000000;

    const LONGLONG generation = ReadAcquire64(&m_captureGeneration);
    const LONGLONG next = (generation | 1) + 2;
    const auto& old = m_capturePackets[(generation >> 1) & 1];
    auto& slot = m_capturePackets[(next >> 1) & 1];
    const ULONG missed = static_cast<ULONG>(m_llPacketCounter - previous - 1);
    const LONGLONG now = KeQueryPerformanceCounter(nullptr).QuadPart;
    WriteNoFence64(&slot.counter, m_llPacketCounter);
    WriteNoFence64(&slot.startQpc, startQpc);

    // Carry forward only unacknowledged notifications. The single writer can lose
    // this CAS only to a reader acknowledging the previous generation.
    if (generation & 1)
    {
        WriteNoFence64(&slot.firstSignal, old.firstSignal);
        WriteULongNoFence(&slot.unpublished, old.unpublished + missed);
        if (InterlockedCompareExchange64(&m_captureGeneration, next, generation) == generation)
            return;
    }
    WriteNoFence64(&slot.firstSignal, now);
    WriteULongNoFence(&slot.unpublished, missed);
    InterlockedExchange64(&m_captureGeneration, next);
}

VOID CMiniportWaveRTStream::UpdatePosition
(
    _In_ LARGE_INTEGER ilQPC
)
{
    if (!m_pDmaBuffer || !m_ulDmaBufferSize || !m_ullPerformanceCounterFrequency.QuadPart) return;
    // Convert ticks to 100ns units.
    LONGLONG  hnsCurrentTime = KSCONVERT_PERFORMANCE_TIME(m_ullPerformanceCounterFrequency.QuadPart, ilQPC);

    // Calculate the time elapsed since the last call to GetPosition() or since the
    // DMA engine started.  Note that the division by 10000 to convert to milliseconds
    // may cause us to lose some of the time, so we will carry the remainder forward
    // to the next GetPosition() call.
    //
    ULONG TimeElapsedInMS = (ULONG)(hnsCurrentTime - m_ullDmaTimeStamp + m_hnsElapsedTimeCarryForward)/10000;

    // Carry forward the remainder of this division so we don't fall behind with our position too much.
    //
    m_hnsElapsedTimeCarryForward = (hnsCurrentTime - m_ullDmaTimeStamp + m_hnsElapsedTimeCarryForward) % 10000;

    // 48 kHz advances by exactly 48 complete frames per millisecond.
    ULONG ByteDisplacement = static_cast<ULONG>(
        (ULONGLONG(m_ulDmaMovementRate) * TimeElapsedInMS) / 1000);

    // Increment presentation position even after last buffer is rendered.
    m_ullPresentationPosition += ByteDisplacement;

    if (m_bCapture)
    {
        WriteBytes(ByteDisplacement);
    }
    else
    {

        if (m_bEoSReceived)
        {
            // since EoS flag is set, we'll need to make sure not to read data beyond EOS position.
            // If driver's current position is less than EoS position, then make sure not to read data beyond EoS.
            if (m_ullWritePosition <= m_ulCurrentWritePosition)
            {
                ByteDisplacement = min(ByteDisplacement, m_ulCurrentWritePosition - (ULONG)m_ullWritePosition);
            }
            // If our current position is ahead of EoS position and we'll wrap around after new position then adjust
            // new position if it crosses EoS.
            else if ((m_ullWritePosition + ByteDisplacement) % m_ulDmaBufferSize < m_ullWritePosition)
            {
                if ((m_ullWritePosition + ByteDisplacement) % m_ulDmaBufferSize > m_ulCurrentWritePosition)
                {
                    ByteDisplacement = ByteDisplacement - (((ULONG)m_ullWritePosition + ByteDisplacement) % m_ulDmaBufferSize - m_ulCurrentWritePosition);
                }
            }
        }

        // Signal completion once the final packet reaches the write cursor.
        if (m_bEoSReceived && !m_bLastBufferRendered
            && (m_ullWritePosition + ByteDisplacement) % m_ulDmaBufferSize == m_ulCurrentWritePosition)
        {
            m_bLastBufferRendered = TRUE;
        }

        if (ByteDisplacement && !InterlockedCompareExchange(&m_copyProtected, 0, 0))
            ReadBytes(ByteDisplacement);
    }

    // Increment the DMA position by the number of bytes displaced since the last
    // call to UpdatePosition() and ensure we properly wrap at buffer length.
    //
    m_ullPlayPosition = m_ullWritePosition =
        (m_ullWritePosition + ByteDisplacement) % m_ulDmaBufferSize;

    // m_ullDmaTimeStamp is updated in both GetPostion and GetLinearPosition calls
    // so m_ullLinearPosition needs to be updated accordingly here
    //
    m_ullLinearPosition += ByteDisplacement;

    // Update the DMA time stamp for the next call to GetPosition()
    //
    m_ullDmaTimeStamp = hnsCurrentTime;

    // Position queries and the timer share m_positionBusy. Publish only after the DMA write.
    if (m_bCapture && m_ulNotificationsPerBuffer)
    {
        const ULONG packetBytes = m_ulDmaBufferSize / m_ulNotificationsPerBuffer;
        if (!packetBytes) return;
        const LONGLONG previous = m_llPacketCounter;
        m_llPacketCounter = m_ullLinearPosition / packetBytes;
        if (m_llPacketCounter > previous)
        {
            PublishCapturePacket(packetBytes, previous);
            SignalPackets(&m_NotificationList);
        }
    }
}

//=============================================================================
#pragma code_seg()
VOID CMiniportWaveRTStream::WriteBytes
(
    _In_ ULONG ByteDisplacement
)
/*++

Routine Description:

Fill the capture buffer, padding underflow with silence.

Arguments:

ByteDisplacement - # of bytes to process.

--*/
{
    const ULONG periods = m_ulNotificationsPerBuffer ? m_ulNotificationsPerBuffer : 1;
    const ULONG periodFrames = m_ulDmaBufferSize / periods / m_pWfExt->Format.nBlockAlign;
    // After a late timer, process only the last DMA revolution.
    const ULONG skipped = ByteDisplacement > m_ulDmaBufferSize ? ByteDisplacement - m_ulDmaBufferSize : 0;
    if (skipped)
    {
        // At most one SHM ring can be waiting. Keep discarded audio out of live DMA pages.
        const ULONG frameBytes = m_pWfExt->Format.nBlockAlign;
        ULONG discard = min(skipped / frameBytes, ASTRAL_CAPACITY);
        BYTE scratch[512];
        while (discard)
        {
            const ULONG frames = min(discard, static_cast<ULONG>(sizeof(scratch)) / frameBytes);
            read_capture_frames(m_CableIndex, scratch, frames, m_pcmBits,
                                periodFrames, m_CaptureStartupRemaining);
            discard -= frames;
        }
    }
    ByteDisplacement -= skipped;
    ULONG bufferOffset = static_cast<ULONG>((m_ullLinearPosition + skipped) % m_ulDmaBufferSize);
    while (ByteDisplacement > 0)
    {
        ULONG runWrite = min(ByteDisplacement, m_ulDmaBufferSize - bufferOffset);

        read_capture_frames(m_CableIndex, m_pDmaBuffer + bufferOffset,
                            runWrite / m_pWfExt->Format.nBlockAlign, m_pcmBits,
                            periodFrames, m_CaptureStartupRemaining);

        bufferOffset = (bufferOffset + runWrite) % m_ulDmaBufferSize;
        ByteDisplacement -= runWrite;
    }
}

//=============================================================================
#pragma code_seg()
VOID CMiniportWaveRTStream::ReadBytes
(
    _In_ ULONG ByteDisplacement
)
/*++

Routine Description:

Publish completed render frames.

Arguments:

ByteDisplacement - # of bytes to process.

--*/
{
    // After a late timer, process only the last DMA revolution.
    const ULONG skipped = ByteDisplacement > m_ulDmaBufferSize ? ByteDisplacement - m_ulDmaBufferSize : 0;
    ByteDisplacement -= skipped;
    ULONG bufferOffset = static_cast<ULONG>((m_ullLinearPosition + skipped) % m_ulDmaBufferSize);
    while (ByteDisplacement > 0)
    {
        ULONG runWrite = min(ByteDisplacement, m_ulDmaBufferSize - bufferOffset);
        write_render_frames(m_CableIndex, m_pDmaBuffer + bufferOffset, runWrite / m_pWfExt->Format.nBlockAlign, m_pcmBits);
        bufferOffset = (bufferOffset + runWrite) % m_ulDmaBufferSize;
        ByteDisplacement -= runWrite;
    }
}

//=============================================================================
#pragma code_seg("PAGE")
STDMETHODIMP_(NTSTATUS)
CMiniportWaveRTStream::SetContentId
(
    _In_  ULONG                   contentId,
    _In_  PCDRMRIGHTS             drmRights
)
/*++

Routine Description:

  Sets DRM content Id for this stream. Also updates the Mixed content Id.

Arguments:

  contentId - new content id

  drmRights - rights for this stream.

Return Value:

  NT status code.

--*/
{
    PAGED_CODE();

    DPF_ENTER(("[CMiniportWaveRT::SetContentId]"));

    NTSTATUS    ntStatus;
    ULONG       ulOldContentId = m_ulContentId;
    if (!drmRights || drmRights->CopyProtect) InterlockedExchange(&m_copyProtected, TRUE);

    m_ulContentId = contentId;

    //
    // Miniport should create a mixed DrmRights.
    //
    ntStatus = m_pMiniport->UpdateDrmRights();

    //
    // Restore the passed-in content Id.
    //
    if (!NT_SUCCESS(ntStatus))
    {
        m_ulContentId = ulOldContentId;
    }

    else if (drmRights && !drmRights->CopyProtect) InterlockedExchange(&m_copyProtected, FALSE);

    //
    // From MSDN:
    //
    // This sample doesn't forward protected content, but if your driver uses
    // lower layer drivers or a different stack to properly work, please see the
    // following info from MSDN:
    //
    // "Before allowing protected content to flow through a data path, the system
    // verifies that the data path is secure. To do so, the system authenticates
    // each module in the data path beginning at the upstream end of the data path
    // and moving downstream. As each module is authenticated, that module gives
    // the system information about the next module in the data path so that it
    // can also be authenticated. To be successfully authenticated, a module's
    // binary file must be signed as DRM-compliant.
    //
    // Two adjacent modules in the data path can communicate with each other in
    // one of several ways. If the upstream module calls the downstream module
    // through IoCallDriver, the downstream module is part of a WDM driver. In
    // this case, the upstream module calls the DrmForwardContentToDeviceObject
    // function to provide the system with the device object representing the
    // downstream module. (If the two modules communicate through the downstream
    // module's COM interface or content handlers, the upstream module calls
    // DrmForwardContentToInterface or DrmAddContentHandlers instead.)
    //
    // DrmForwardContentToDeviceObject performs the same function as
    // PcForwardContentToDeviceObject and IDrmPort2::ForwardContentToDeviceObject."
    //
    // Other supported DRM DDIs for down-level module validation are:
    // DrmForwardContentToInterfaces and DrmAddContentHandlers.
    //
    // For more information, see MSDN's DRM Functions and Interfaces.
    //

    return ntStatus;
} // SetContentId

//=============================================================================
#pragma code_seg()
void
TimerNotifyRT
(
    _In_      PEX_TIMER    Timer,
    _In_opt_  PVOID        DeferredContext
)
{
    LARGE_INTEGER qpc;
    LARGE_INTEGER qpcFrequency;
    BOOL bufferCompleted = FALSE;

    UNREFERENCED_PARAMETER(Timer);

    _IRQL_limited_to_(DISPATCH_LEVEL);

    CMiniportWaveRTStream* _this = (CMiniportWaveRTStream*)DeferredContext;

    if (NULL == _this)
    {
        return;
    }

    // A concurrent position query advances the same clock. Never spin in the timer.
    if (_this->m_bCapture)
    {
        auto& stats = _this->m_captureStats;
        const LONGLONG now = KeQueryPerformanceCounter(nullptr).QuadPart;
        const LONGLONG last = InterlockedExchange64(&stats.lastTimer, now);
        if (last && now - last > stats.maxTimerTicks)
            InterlockedExchange64(&stats.maxTimerTicks, now - last);
    }
    if (InterlockedCompareExchange(&_this->m_positionBusy, 1, 0))
    {
        if (_this->m_bCapture) InterlockedIncrement(&_this->m_captureStats.busyTimers);
        return;
    }
    if (_this->m_KsState != KSSTATE_RUN || !_this->m_ullPerformanceCounterFrequency.QuadPart)
    {
        InterlockedExchange(&_this->m_positionBusy, 0);
        return;
    }

    qpc = KeQueryPerformanceCounter(&qpcFrequency);

    // Convert ticks to 100ns units.
    LONGLONG  hnsCurrentTime = KSCONVERT_PERFORMANCE_TIME(_this->m_ullPerformanceCounterFrequency.QuadPart, qpc);

    // Calculate the time elapsed since the last we ran DPC that matched Notification interval. Note that the division by 10000
    // to convert to milliseconds may cause us to lose some of the time, so we will carry the remainder forward.

    ULONG TimeElapsedInMS = (ULONG)(hnsCurrentTime - _this->m_ullLastDPCTimeStamp + _this->m_hnsDPCTimeCarryForward)/10000;

    if (_this->m_bCapture)
    {
        const LONGLONG previous = _this->m_llPacketCounter;
        _this->UpdatePosition(qpc);
        if (_this->m_llPacketCounter - previous > 1)
            ++_this->m_captureStats.multiTimers;
        goto End;
    }

    if (TimeElapsedInMS >= _this->m_ulNotificationIntervalMs)
    {
        // Carry forward the time greater than notification interval to adjust time to signal next buffer completion event accordingly.
        _this->m_hnsDPCTimeCarryForward = hnsCurrentTime - _this->m_ullLastDPCTimeStamp + _this->m_hnsDPCTimeCarryForward - (_this->m_ulNotificationIntervalMs * 10000);
        // Save the last time DPC ran at notification interval
        _this->m_ullLastDPCTimeStamp = hnsCurrentTime;
        bufferCompleted = TRUE;
    }

    if (!bufferCompleted && !_this->m_bEoSReceived)
    {
        goto End;
    }

    _this->UpdatePosition(qpc);

    if (!_this->m_bEoSReceived)
    {
        _this->m_llPacketCounter++;
    }

    if (_this->m_KsState != KSSTATE_RUN)
    {
        goto End;
    }

    // Send buffer completion event if either of the following is true
    // 1. Driver consumed a complete buffer for this stream
    // 2. Driver consumed a partial buffer containing EoS for this stream

    if (bufferCompleted || _this->m_bLastBufferRendered)
        SignalPackets(&_this->m_NotificationList);
    if (_this->m_bLastBufferRendered)
    {
        ExCancelTimer(_this->m_pNotificationTimer, NULL);
    }

End:
    InterlockedExchange(&_this->m_positionBusy, 0);
    return;
}
//=============================================================================

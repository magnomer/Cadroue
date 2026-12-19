#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LHeadcountEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, byte*, byte*, LHeadcountVerdict> LHeadcountRelayEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, nuint*, LHeadcountOffer> LHeadcountOfferEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LHeadcountVerdict> LHeadcountBatchEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LHeadcountJobItem*, void>,
        delegate* unmanaged<nint, LHeadcountBatchItem*, void>, LHeadcountVerdict> LHeadcountDetailEntry;
    private readonly delegate* unmanaged<void*, byte*, LHeadcountVerdict> LHeadcountLoadEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, byte, byte, byte*, nuint, LHeadcountVerdict>
        LHeadcountSelectionEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LHeadcountViewItem*, void>,
        LHeadcountVerdict> LHeadcountViewEntry;

    private LHeadcountEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LHeadcountRelayEntry = (delegate* unmanaged<void*, byte*, byte*, byte*, LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_relay_apply");
        LHeadcountOfferEntry = (delegate* unmanaged<void*, byte*, byte*, nuint*, LHeadcountOffer>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_offer_read");
        LHeadcountBatchEntry = (delegate* unmanaged<void*, byte*, byte*, LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_batch_select");
        LHeadcountDetailEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LHeadcountJobItem*,
            void>, delegate* unmanaged<nint, LHeadcountBatchItem*, void>, LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_detail_read");
        LHeadcountLoadEntry = (delegate* unmanaged<void*, byte*, LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_entrance_load");
        LHeadcountSelectionEntry = (delegate* unmanaged<void*, byte*, byte*, byte, byte, byte*, nuint,
            LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_entrance_select");
        LHeadcountViewEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LHeadcountViewItem*,
            void>, LHeadcountVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "headcount_list_read");
    }

    public static LHeadcountEntrance LHeadcountEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private delegate LHeadcountVerdict LHeadcountResultAction(
        void* lConductSession, byte* lHeadcountTabBytes, nint lHeadcountContext);

    private LHeadcountReply<Value?> LHeadcountResultRead<Value>(
        Guid lHeadcountTab, LHeadcountResultAction lHeadcountAction)
    {
        LConductBox<Value> lHeadcountSlot = new();
        using GCHandle<LConductBox<Value>> lHeadcountHolder = new(lHeadcountSlot);
        LHeadcountVerdict lHeadcountVerdict = lConductEntrance.LConductTabRun(
            lHeadcountTab, (lConductSession, lHeadcountTabBytes) =>
            lHeadcountAction(lConductSession, lHeadcountTabBytes,
                GCHandle<LConductBox<Value>>.ToIntPtr(lHeadcountHolder)));
        return new(lHeadcountVerdict, lHeadcountSlot.lConductValue);
    }

    private static void LHeadcountResultAccept<Value>(nint lHeadcountContext, Value lHeadcountValue) =>
        GCHandle<LConductBox<Value>>.FromIntPtr(lHeadcountContext).Target.lConductValue = lHeadcountValue;

    public LHeadcountReply<LHeadcountView?> LHeadcountListRead(Guid lHeadcountTab) =>
        LHeadcountResultRead<LHeadcountView?>(lHeadcountTab,
            (lConductSession, lHeadcountTabBytes, lHeadcountContext) =>
            LHeadcountViewEntry(
                lConductSession, lHeadcountTabBytes, lHeadcountContext, &LHeadcountViewAccept));

    public LHeadcountReply<LHeadcountDetail?> LHeadcountDetailRead(Guid lHeadcountTab) =>
        LHeadcountResultRead<LHeadcountDetail?>(lHeadcountTab,
            (lConductSession, lHeadcountTabBytes, lHeadcountContext) =>
            LHeadcountDetailEntry(
                lConductSession, lHeadcountTabBytes, lHeadcountContext, &LHeadcountJobAccept, &LHeadcountBatchAccept));

    private delegate LHeadcountVerdict LHeadcountSelectionAction(
        void* lConductSession, byte* lHeadcountTabBytes, byte* lHeadcountRowBytes);

    private LHeadcountVerdict LHeadcountSelectionRun(
        Guid lHeadcountTab, Guid lHeadcountIdentity, LHeadcountSelectionAction lHeadcountAction) =>
        lConductEntrance.LConductTabRun(lHeadcountTab, (lConductSession, lHeadcountTabBytes) =>
            LIdentityEntrance.LIdentityRun(lHeadcountIdentity, lHeadcountRowBytes =>
                lHeadcountAction(lConductSession, lHeadcountTabBytes, lHeadcountRowBytes)));

    public (LHeadcountOffer, nuint) LHeadcountOfferRead(Guid lHeadcountTab, Guid lHeadcountIdentity) =>
        lConductEntrance.LConductTabRun(lHeadcountTab, (lConductSession, lHeadcountTabBytes) =>
            LIdentityEntrance.LIdentityRun(lHeadcountIdentity, lHeadcountRowBytes =>
            {
                nuint lHeadcountCount;
                LHeadcountOffer lHeadcountOffer = LHeadcountOfferEntry(
                    lConductSession, lHeadcountTabBytes, lHeadcountRowBytes, &lHeadcountCount);
                return (lHeadcountOffer, lHeadcountCount);
            }));

    public LHeadcountVerdict LHeadcountRelayApply(
        Guid lHeadcountTab, Guid lHeadcountIdentity, Guid lHeadcountTarget) =>
        LHeadcountSelectionRun(lHeadcountTab, lHeadcountIdentity,
            (lConductSession, lHeadcountTabBytes, lHeadcountRowBytes) =>
                LIdentityEntrance.LIdentityRun(lHeadcountTarget, lHeadcountTargetBytes =>
                    LHeadcountRelayEntry(
                        lConductSession, lHeadcountTabBytes, lHeadcountRowBytes, lHeadcountTargetBytes)));

    public LHeadcountVerdict LHeadcountBatchSelect(Guid lHeadcountTab, Guid lHeadcountBatch) =>
        LHeadcountSelectionRun(lHeadcountTab, lHeadcountBatch,
            (lConductSession, lHeadcountTabBytes, lHeadcountRowBytes) =>
            LHeadcountBatchEntry(lConductSession, lHeadcountTabBytes, lHeadcountRowBytes));

    public LHeadcountVerdict LHeadcountEntranceSelect(
        Guid lHeadcountTab,
        Guid lHeadcountIdentity,
        bool lHeadcountRange,
        bool lHeadcountInversion,
        ReadOnlySpan<Guid> lHeadcountOrder)
    {
        byte[] lHeadcountBytes = new byte[lHeadcountOrder.Length * 16];
        int lHeadcountOffset = 0;
        foreach (Guid lHeadcountItem in lHeadcountOrder)
        {
            LIdentityEntrance.LIdentityWrite(lHeadcountItem, lHeadcountBytes.AsSpan(lHeadcountOffset, 16));
            lHeadcountOffset += 16;
        }
        nuint lHeadcountCount = nuint.CreateChecked(lHeadcountOrder.Length);
        return LHeadcountSelectionRun(lHeadcountTab, lHeadcountIdentity,
            (lConductSession, lHeadcountTabBytes, lHeadcountRowBytes) =>
        {
            fixed (byte* lHeadcountOrderBytes = lHeadcountBytes)
            {
                return LHeadcountSelectionEntry(
                    lConductSession, lHeadcountTabBytes, lHeadcountRowBytes,
                    Unsafe.BitCast<bool, byte>(lHeadcountRange), Unsafe.BitCast<bool, byte>(lHeadcountInversion),
                    lHeadcountOrderBytes, lHeadcountCount);
            }
        });
    }

    [UnmanagedCallersOnly]
    private static void LHeadcountViewAccept(nint lHeadcountContext, LHeadcountViewItem* lHeadcountView) =>
        LHeadcountResultAccept<LHeadcountView?>(lHeadcountContext,
            new LHeadcountView(lHeadcountView->lHeadcountSharing != 0,
            LProseEntrance.LProseArrayRead<LHeadcountSheetItem, LHeadcountSheet>(
                lHeadcountView->lHeadcountSheetPointer, lHeadcountView->lHeadcountSheetCount, &LHeadcountSheetRead)));

    private static LHeadcountSheet LHeadcountSheetRead(LHeadcountSheetItem lHeadcountItem) =>
        new(
            LIdentityEntrance.LIdentityRead(lHeadcountItem.lHeadcountBatch),
            lHeadcountItem.lHeadcountOpening.LHeadcountPresence != 0, lHeadcountItem.lHeadcountOpening.LHeadcountValue,
            lHeadcountItem.lHeadcountInputNumber,
            lHeadcountItem.lHeadcountCompletion != 0, lHeadcountItem.lHeadcountSelection != 0,
            LProseEntrance.LProseArrayRead<LHeadcountGroupItem, LHeadcountFolio>(
                lHeadcountItem.lHeadcountGroupPointer, lHeadcountItem.lHeadcountGroupCount, &LHeadcountGroupRead));

    private static LHeadcountFolio LHeadcountGroupRead(LHeadcountGroupItem lHeadcountItem) =>
        new(
            lHeadcountItem.lHeadcountName.LHeadcountPresence != 0,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountName.LHeadcountValue),
            LProseEntrance.LProseArrayRead<LHeadcountLineItem, LHeadcountLine>(
                lHeadcountItem.lHeadcountLinePointer, lHeadcountItem.lHeadcountLineCount, &LHeadcountLineRead));

    private static LHeadcountLine LHeadcountLineRead(LHeadcountLineItem lHeadcountItem) =>
        new(
            LIdentityEntrance.LIdentityRead(lHeadcountItem.lHeadcountIdentity),
            lHeadcountItem.lHeadcountKind,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountTabByte, lHeadcountItem.lHeadcountTabLength),
            lHeadcountItem.lHeadcountName.LHeadcountPresence != 0,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountName.LHeadcountValue),
            lHeadcountItem.lHeadcountMeasurement != 0, lHeadcountItem.lHeadcountUrgency != 0,
            LHourglassEntrance.LHourglassRead(lHeadcountItem.lHeadcountLowWord, lHeadcountItem.lHeadcountHighWord),
            lHeadcountItem.lHeadcountFraction,
            lHeadcountItem.lHeadcountCondition, lHeadcountItem.lHeadcountKeeper,
            lHeadcountItem.lHeadcountRatio.LHeadcountPresence != 0, lHeadcountItem.lHeadcountRatio.LHeadcountValue,
            lHeadcountItem.lHeadcountStage != 0,
            lHeadcountItem.lHeadcountSubject != 0, lHeadcountItem.lHeadcountSelection != 0);

    private static LHeadcountExtraPair LHeadcountExtraRead(LHeadcountExtraItem lHeadcountItem) =>
        new(
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountKey),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountValue));

    private static LHeadcountSide LHeadcountSideRead(in LHeadcountSideItem lHeadcountItem) =>
        new(
            lHeadcountItem.lHeadcountSizeState, lHeadcountItem.lHeadcountSize,
            lHeadcountItem.lHeadcountWidth, lHeadcountItem.lHeadcountHeight,
            lHeadcountItem.lHeadcountScaleState,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountScale),
            lHeadcountItem.lHeadcountFrequency,
            lHeadcountItem.lHeadcountRateState,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountRate),
            lHeadcountItem.lHeadcountIntervalState, lHeadcountItem.lHeadcountKeyframe,
            lHeadcountItem.lHeadcountDurationState, lHeadcountItem.lHeadcountDuration,
            lHeadcountItem.lHeadcountLoudnessState, lHeadcountItem.lHeadcountLoudness,
            LHeadcountOptionRead(lHeadcountItem.lHeadcountCoding),
            lHeadcountItem.lHeadcountBitrate,
            lHeadcountItem.lHeadcountSamplerate,
            LHeadcountOptionRead(lHeadcountItem.lHeadcountExtension));

    private static LHeadcountOption<string> LHeadcountOptionRead(
        LHeadcountOption<LProseItem> lHeadcountOption) =>
        new(lHeadcountOption.LHeadcountPresence, LProseEntrance.LProseRead(lHeadcountOption.LHeadcountValue));

    private static LHeadcountEncoding LHeadcountEncodingRead(in LHeadcountEncodingItem lHeadcountItem) =>
        new(
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountMode),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountStream),
            lHeadcountItem.lHeadcountConversion != 0,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountEncoder),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountControl),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountQuality),
            LHeadcountOptionRead(lHeadcountItem.lHeadcountSpeed),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountPixel),
            LProseEntrance.LProseArrayRead<LHeadcountExtraItem, LHeadcountExtraPair>(
                lHeadcountItem.lHeadcountExtraPointer, lHeadcountItem.lHeadcountExtraCount, &LHeadcountExtraRead),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountSamplerate),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountChannels));

    private static LHeadcountExit? LHeadcountExitRead(in LHeadcountExitItem lHeadcountItem) =>
        lHeadcountItem.lHeadcountExitPresence != 0
            ? new(
                lHeadcountItem.lHeadcountExitCode,
                LProseEntrance.LProseRead(lHeadcountItem.lHeadcountExitKey),
                lHeadcountItem.lHeadcountSymbolPresence != 0
                    ? LProseEntrance.LProseRead(lHeadcountItem.lHeadcountExitSymbol)
                    : null,
                lHeadcountItem.lHeadcountExitVisibility != 0)
            : null;

    private static LHeadcountJob LHeadcountJobRead(in LHeadcountJobItem lHeadcountItem) =>
        new(
            LHeadcountSideRead(lHeadcountItem.lHeadcountSource),
            LHeadcountSideRead(lHeadcountItem.lHeadcountOutput),
            lHeadcountItem.lHeadcountSound != 0,
            lHeadcountItem.lHeadcountMeter,
            lHeadcountItem.lHeadcountCondition, lHeadcountItem.lHeadcountPhase,
            lHeadcountItem.lHeadcountKeeper,
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountMessage),
            LHeadcountExitRead(lHeadcountItem.lHeadcountExit),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountTab),
            LProseEntrance.LProseArrayRead(
                lHeadcountItem.lHeadcountSourcePointer, lHeadcountItem.lHeadcountSourceCount),
            LProseEntrance.LProseRead(lHeadcountItem.lHeadcountDestination),
            lHeadcountItem.lHeadcountCreation,
            lHeadcountItem.lHeadcountOnset, lHeadcountItem.lHeadcountTerminus,
            lHeadcountItem.lHeadcountAttemptNumber,
            lHeadcountItem.lHeadcountUrgency != 0,
            LHeadcountEncodingRead(lHeadcountItem.lHeadcountVideo),
            LHeadcountEncodingRead(lHeadcountItem.lHeadcountAudio));

    private static LHeadcountBatch LHeadcountBatchRead(in LHeadcountBatchItem lHeadcountItem) =>
        new(
            lHeadcountItem.lHeadcountMeter,
            lHeadcountItem.lHeadcountSourceTotal, lHeadcountItem.lHeadcountOutputTotal,
            LProseEntrance.LProseArrayRead(
                lHeadcountItem.lHeadcountSourcePointer, lHeadcountItem.lHeadcountSourceCount),
            LProseEntrance.LProseArrayRead(
                lHeadcountItem.lHeadcountOutputPointer, lHeadcountItem.lHeadcountOutputCount));

    public LHeadcountVerdict LHeadcountEntranceLoad(Guid lHeadcountTab) =>
        lConductEntrance.LConductTabRun(lHeadcountTab, (lConductSession, lHeadcountTabBytes) =>
            LHeadcountLoadEntry(lConductSession, lHeadcountTabBytes));

    [UnmanagedCallersOnly]
    private static void LHeadcountJobAccept(nint lHeadcountContext, LHeadcountJobItem* lHeadcountItem) =>
        LHeadcountResultAccept<LHeadcountDetail?>(lHeadcountContext, LHeadcountJobRead(*lHeadcountItem));

    [UnmanagedCallersOnly]
    private static void LHeadcountBatchAccept(nint lHeadcountContext, LHeadcountBatchItem* lHeadcountItem) =>
        LHeadcountResultAccept<LHeadcountDetail?>(lHeadcountContext, LHeadcountBatchRead(*lHeadcountItem));
}

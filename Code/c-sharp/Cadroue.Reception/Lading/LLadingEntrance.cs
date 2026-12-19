#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LLadingEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LLadingReadingView*, void>,
        LLadingVerdict> LLadingBoardEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint*, nuint, LLadingVerdict> LLadingCheckEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint*, nuint, nint,
        delegate* unmanaged<nint, LLadingReadingView*, void>, byte*, LLadingVerdict> LLadingAddEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LLadingReadingView*, void>,
        LLadingVerdict> LLadingClearEntry;
    private readonly delegate* unmanaged<void*, byte*, ulong*, nuint, nint,
        delegate* unmanaged<nint, LLadingReadingView*, void>, LLadingVerdict> LLadingRemoveEntry;
    private readonly delegate* unmanaged<void*, byte*, LLadingVerdict> LLadingPendingEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LLadingSelectionView*, void>,
        LLadingVerdict> LLadingReadEntry;
    private readonly delegate* unmanaged<void*, byte*, ulong*, nuint, byte, char*, nuint, LLadingVerdict>
        LLadingSaveEntry;

    private LLadingEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LLadingBoardEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LLadingReadingView*,
            void>, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_board_read");
        LLadingCheckEntry = (delegate* unmanaged<void*, byte*, char*, nuint*, nuint, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_drop_check");
        LLadingAddEntry = (delegate* unmanaged<void*, byte*, char*, nuint*, nuint, nint,
            delegate* unmanaged<nint, LLadingReadingView*, void>, byte*, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_entrance_add");
        LLadingClearEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LLadingReadingView*, void>, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_entrance_clear");
        LLadingRemoveEntry = (delegate* unmanaged<void*, byte*, ulong*, nuint, nint,
            delegate* unmanaged<nint,
            LLadingReadingView*, void>, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_entrance_remove");
        LLadingPendingEntry = (delegate* unmanaged<void*, byte*, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_pending_clear");
        LLadingReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LLadingSelectionView*, void>, LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_selection_read");
        LLadingSaveEntry = (delegate* unmanaged<void*, byte*, ulong*, nuint, byte, char*, nuint,
            LLadingVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "lading_selection_save");
    }

    public static LLadingEntrance LLadingEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private delegate LLadingVerdict LLadingReadingAction(
        void* lConductSession,
        byte* lLadingTab,
        nint lLadingContext,
        delegate* unmanaged<nint, LLadingReadingView*, void> lLadingSink,
        byte* lLadingAddition);

    private sealed class LLadingReadingSlot
    {
        public bool LLadingNumberPresence { get; set; }
        public ulong LLadingNumber { get; set; }
        public LLadingRow[] LLadingEntries { get; set; } = [];
    }

    private sealed class LLadingSelectionSlot
    {
        public ulong[] LLadingNumbers { get; set; } = [];
        public bool LLadingPreviewPresence { get; set; }
        public string LLadingPreview { get; set; } = string.Empty;
    }

    public LLadingReading LLadingBoardRead(Guid lLadingTab) =>
        LLadingReadingRun(lLadingTab, (lConductSession, lLadingBytes, lLadingContext, lLadingSink, _) =>
            LLadingBoardEntry(lConductSession, lLadingBytes, lLadingContext, lLadingSink));

    public LLadingVerdict LLadingDropCheck(Guid lLadingTab, ReadOnlySpan<string> lLadingPaths) =>
        lConductEntrance.LConductPathsRun(lLadingTab, lLadingPaths,
            (lConductSession, lLadingBytes, lLadingUnits, lLadingLengths, lLadingCount) =>
                LLadingCheckEntry(
                    lConductSession, lLadingBytes, lLadingUnits, lLadingLengths, lLadingCount));

    public LLadingReading LLadingEntranceAdd(Guid lLadingTab, ReadOnlySpan<string> lLadingPaths)
    {
        (char[] lLadingUnits, nuint[] lLadingLengths) = LProseEntrance.LProsePathsBuild(lLadingPaths);
        return LLadingReadingRun(lLadingTab,
            (lConductSession, lLadingBytes, lLadingContext, lLadingSink, lLadingAddition) =>
            {
                fixed (char* lLadingUnitPointer = lLadingUnits)
                fixed (nuint* lLadingLengthPointer = lLadingLengths)
                {
                    return LLadingAddEntry(lConductSession, lLadingBytes,
                        lLadingUnitPointer, lLadingLengthPointer, nuint.CreateChecked(lLadingLengths.Length),
                        lLadingContext, lLadingSink, lLadingAddition);
                }
            });
    }

    public LLadingReading LLadingEntranceRemove(Guid lLadingTab, ReadOnlySpan<ulong> lLadingNumbers)
    {
        ulong[] lLadingArray = lLadingNumbers.ToArray();
        return LLadingReadingRun(lLadingTab, (lConductSession, lLadingBytes, lLadingContext, lLadingSink, _) =>
        {
            fixed (ulong* lLadingPointer = lLadingArray)
            {
                return LLadingRemoveEntry(
                    lConductSession,
                    lLadingBytes,
                    lLadingPointer, nuint.CreateChecked(lLadingArray.Length),
                    lLadingContext,
                    lLadingSink);
            }
        });
    }

    public LLadingReading LLadingEntranceClear(Guid lLadingTab) =>
        LLadingReadingRun(lLadingTab, (lConductSession, lLadingBytes, lLadingContext, lLadingSink, _) =>
            LLadingClearEntry(lConductSession, lLadingBytes, lLadingContext, lLadingSink));

    public LLadingVerdict LLadingPendingClear(Guid lLadingTab) =>
        lConductEntrance.LConductTabRun(lLadingTab, (lConductSession, lLadingBytes) =>
            LLadingPendingEntry(lConductSession, lLadingBytes));

    public LLadingSelection LLadingSelectionRead(Guid lLadingTab)
    {
        LLadingSelectionSlot lLadingSlot = new();
        using GCHandle<LLadingSelectionSlot> lLadingHolder = new(lLadingSlot);
        LLadingVerdict lLadingVerdict = lConductEntrance.LConductTabRun(lLadingTab, (lConductSession, lLadingBytes) =>
            LLadingReadEntry(
                lConductSession,
                lLadingBytes, GCHandle<LLadingSelectionSlot>.ToIntPtr(lLadingHolder),
                &LLadingSelectionAccept));
        return new LLadingSelection(
            lLadingVerdict,
            lLadingSlot.LLadingNumbers,
            lLadingSlot.LLadingPreviewPresence,
            lLadingSlot.LLadingPreview);
    }

    public LLadingVerdict LLadingSelectionSave(
        Guid lLadingTab,
        ReadOnlySpan<ulong> lLadingNumbers,
        bool lLadingPresence,
        string lLadingPreview)
    {
        ulong[] lLadingArray = lLadingNumbers.ToArray();
        return lConductEntrance.LConductTabRun(lLadingTab, (lConductSession, lLadingBytes) =>
        {
            fixed (ulong* lLadingPointer = lLadingArray)
            fixed (char* lLadingUnits = lLadingPreview)
            {
                return LLadingSaveEntry(
                    lConductSession,
                    lLadingBytes,
                    lLadingPointer, nuint.CreateChecked(lLadingArray.Length),
                    Unsafe.BitCast<bool, byte>(lLadingPresence),
                    lLadingUnits, nuint.CreateChecked(lLadingPreview.Length));
            }
        });
    }

    private LLadingReading LLadingReadingRun(Guid lLadingTab, LLadingReadingAction lLadingAction)
    {
        LLadingReadingSlot lLadingSlot = new();
        using GCHandle<LLadingReadingSlot> lLadingHolder = new(lLadingSlot);
        byte lLadingAddition = 0;
        LLadingVerdict lLadingVerdict = lConductEntrance.LConductTabRun(lLadingTab, (lConductSession, lLadingBytes) =>
        {
            byte lLadingFlag = 0;
            LLadingVerdict lLadingReply = lLadingAction(
                lConductSession,
                lLadingBytes, GCHandle<LLadingReadingSlot>.ToIntPtr(lLadingHolder),
                &LLadingReadingAccept,
                &lLadingFlag);
            lLadingAddition = lLadingFlag;
            return lLadingReply;
        });
        return new LLadingReading(
            lLadingVerdict, lLadingSlot.LLadingNumberPresence, lLadingSlot.LLadingNumber,
            lLadingSlot.LLadingEntries, lLadingAddition != 0);
    }

    [UnmanagedCallersOnly]
    private static void LLadingReadingAccept(nint lLadingContext, LLadingReadingView* lLadingView)
    {
        LLadingReadingSlot lLadingSlot = GCHandle<LLadingReadingSlot>.FromIntPtr(lLadingContext).Target;
        lLadingSlot.LLadingNumberPresence = lLadingView->lLadingNumberPresence != 0;
        lLadingSlot.LLadingNumber = lLadingView->lLadingNumber;
        lLadingSlot.LLadingEntries = LLadingEntriesRead(lLadingView->lLadingEntries, lLadingView->lLadingEntryCount);
    }

    [UnmanagedCallersOnly]
    private static void LLadingSelectionAccept(nint lLadingContext, LLadingSelectionView* lLadingView)
    {
        LLadingSelectionSlot lLadingSlot = GCHandle<LLadingSelectionSlot>.FromIntPtr(lLadingContext).Target;
        int lLadingCount = int.CreateChecked(lLadingView->lLadingNumberCount);
        lLadingSlot.LLadingNumbers = new ReadOnlySpan<ulong>(lLadingView->lLadingNumbers, lLadingCount).ToArray();
        lLadingSlot.LLadingPreviewPresence = lLadingView->lLadingPreviewPresence != 0;
        lLadingSlot.LLadingPreview = LProseEntrance.LProseRead(
            lLadingView->lLadingPreviewBytes, lLadingView->lLadingPreviewLength);
    }
    private static LLadingRow[] LLadingEntriesRead(LLadingEntryItem* lLadingItems, nuint lLadingCount) =>
        LProseEntrance.LProseArrayRead<LLadingEntryItem, LLadingRow>(lLadingItems, lLadingCount, &LLadingEntryRead);
    private static LLadingRow LLadingEntryRead(LLadingEntryItem lLadingItem) =>
        new(
            lLadingItem.lLadingEntryNumber,
            LProseEntrance.LProseRead(lLadingItem.lLadingPathBytes, lLadingItem.lLadingPathLength),
            lLadingItem.lLadingEntrySeal != 0);
}

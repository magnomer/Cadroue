#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LRoundsmanEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LRoundsmanVerdict> LRoundsmanCancelEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, LRoundsmanVerdict> LRoundsmanCheckEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, nint,
        delegate* unmanaged<nint, LRoundsmanReadingItem*, void>, LRoundsmanVerdict> LRoundsmanOpenEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LRoundsmanReadingItem*, void>,
        LRoundsmanVerdict> LRoundsmanReadEntry;

    private LRoundsmanEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LRoundsmanCancelEntry = (delegate* unmanaged<void*, LRoundsmanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "roundsman_entrance_cancel");
        LRoundsmanCheckEntry = (delegate* unmanaged<void*, char*, nuint, LRoundsmanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "roundsman_entrance_check");
        LRoundsmanOpenEntry = (delegate* unmanaged<void*, char*, nuint, nint, delegate* unmanaged<nint,
            LRoundsmanReadingItem*, void>, LRoundsmanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "roundsman_open");
        LRoundsmanReadEntry = (delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LRoundsmanReadingItem*,
            void>,
            LRoundsmanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "roundsman_read");
    }

    public static LRoundsmanEntrance LRoundsmanEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private delegate LRoundsmanVerdict LRoundsmanReadingAction(void* lConductSession, nint lRoundsmanContext);

    private sealed class LRoundsmanReadingSlot
    {
        public bool LRoundsmanPresence { get; set; }
        public bool LRoundsmanRevisionPresence { get; set; }
        public string LRoundsmanRevision { get; set; } = string.Empty;
        public LRoundsmanLocationKind LRoundsmanLocationKind { get; set; }
        public string LRoundsmanLocationFolder { get; set; } = string.Empty;
        public nuint LRoundsmanShortfall { get; set; }
        public LRoundsmanRow[] LRoundsmanRowList { get; set; } = [];
    }

    public LRoundsmanReading LRoundsmanEntranceRead() =>
        LRoundsmanReadingRun((lConductSession, lRoundsmanContext) =>
            LRoundsmanReadEntry(
                lConductSession,
                lRoundsmanContext,
                &LRoundsmanReadingAccept));

    public LRoundsmanReading LRoundsmanEntranceOpen(string lRoundsmanFolder) =>
        LRoundsmanReadingRun((lConductSession, lRoundsmanContext) =>
        {
            fixed (char* lRoundsmanBuffer = lRoundsmanFolder)
            {
                return LRoundsmanOpenEntry(
                    lConductSession,
                    lRoundsmanBuffer,
                    nuint.CreateChecked(lRoundsmanFolder.Length),
                    lRoundsmanContext,
                    &LRoundsmanReadingAccept);
            }
        });

    public LRoundsmanVerdict LRoundsmanEntranceCheck(string lRoundsmanFolder)
    {
        LRoundsmanVerdict lRoundsmanVerdict = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lRoundsmanBuffer = lRoundsmanFolder)
            {
                lRoundsmanVerdict = LRoundsmanCheckEntry(
                    lConductSession,
                    lRoundsmanBuffer,
                    nuint.CreateChecked(lRoundsmanFolder.Length));
            }
        });
        return lRoundsmanVerdict;
    }

    public LRoundsmanVerdict LRoundsmanEntranceCancel()
    {
        LRoundsmanVerdict lRoundsmanVerdict = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lRoundsmanVerdict = LRoundsmanCancelEntry(lConductSession));
        return lRoundsmanVerdict;
    }

    private LRoundsmanReading LRoundsmanReadingRun(LRoundsmanReadingAction lRoundsmanAction)
    {
        LRoundsmanReadingSlot lRoundsmanSlot = new();
        LRoundsmanVerdict lRoundsmanVerdict = default;
        using GCHandle<LRoundsmanReadingSlot> lRoundsmanHolder = new(lRoundsmanSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lRoundsmanVerdict = lRoundsmanAction(
                lConductSession,
                GCHandle<LRoundsmanReadingSlot>.ToIntPtr(lRoundsmanHolder)));
        return new LRoundsmanReading(
            lRoundsmanVerdict,
            lRoundsmanSlot.LRoundsmanPresence,
            lRoundsmanSlot.LRoundsmanRevisionPresence,
            lRoundsmanSlot.LRoundsmanRevision,
            lRoundsmanSlot.LRoundsmanLocationKind,
            lRoundsmanSlot.LRoundsmanLocationFolder,
            lRoundsmanSlot.LRoundsmanShortfall,
            lRoundsmanSlot.LRoundsmanRowList);
    }

    [UnmanagedCallersOnly]
    private static void LRoundsmanReadingAccept(
        nint lRoundsmanContext,
        LRoundsmanReadingItem* lRoundsmanItem)
    {
        int lRoundsmanRowTotal = int.CreateChecked(lRoundsmanItem->lRoundsmanRowCount);
        LRoundsmanRow[] lRoundsmanRows = new LRoundsmanRow[lRoundsmanRowTotal];
        LRoundsmanRowItem* lRoundsmanRow = lRoundsmanItem->lRoundsmanRowPointer;
        foreach (ref LRoundsmanRow lRoundsmanRowResult in lRoundsmanRows.AsSpan())
        {
            int lRoundsmanFilterTotal = int.CreateChecked(lRoundsmanRow->lRoundsmanFilterCount);
            string[] lRoundsmanFilters = new string[lRoundsmanFilterTotal];
            LRoundsmanFilterItem* lRoundsmanFilterItem = lRoundsmanRow->lRoundsmanFilterPointer;
            foreach (ref string lRoundsmanFilterResult in lRoundsmanFilters.AsSpan())
            {
                lRoundsmanFilterResult = LProseEntrance.LProseRead(
                    lRoundsmanFilterItem->lRoundsmanFilterByte,
                    lRoundsmanFilterItem->lRoundsmanFilterLength);
                lRoundsmanFilterItem++;
            }
            lRoundsmanRowResult = new LRoundsmanRow(
                lRoundsmanRow->lRoundsmanFeature,
                lRoundsmanRow->lRoundsmanGroup,
                lRoundsmanFilters,
                lRoundsmanRow->lRoundsmanState);
            lRoundsmanRow++;
        }
        LRoundsmanReadingSlot lRoundsmanSlot =
            GCHandle<LRoundsmanReadingSlot>.FromIntPtr(lRoundsmanContext).Target;
        lRoundsmanSlot.LRoundsmanPresence = true;
        lRoundsmanSlot.LRoundsmanRevisionPresence = lRoundsmanItem->lRoundsmanRevisionPresence != 0;
        lRoundsmanSlot.LRoundsmanRevision = LProseEntrance.LProseRead(
            lRoundsmanItem->lRoundsmanRevisionByte,
            lRoundsmanItem->lRoundsmanRevisionLength);
        lRoundsmanSlot.LRoundsmanLocationKind = lRoundsmanItem->lRoundsmanLocationKind;
        lRoundsmanSlot.LRoundsmanLocationFolder = LProseEntrance.LProseRead(
            lRoundsmanItem->lRoundsmanLocationByte,
            lRoundsmanItem->lRoundsmanLocationLength);
        lRoundsmanSlot.LRoundsmanShortfall = lRoundsmanItem->lRoundsmanShortfall;
        lRoundsmanSlot.LRoundsmanRowList = lRoundsmanRows;
    }
}

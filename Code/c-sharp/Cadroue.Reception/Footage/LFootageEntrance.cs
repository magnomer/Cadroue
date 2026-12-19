using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LFootageEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, char*, nuint, byte> LFootageOpenEntry;
    private readonly delegate* unmanaged<void*, byte> LFootageCloseEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, ulong*, long*,
        byte> LFootageReadEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LFootageTrackView*, void>,
        LFootageVerdict> LFootageTrackEntry;
    private readonly delegate* unmanaged<void*, byte*, ulong, uint, byte, nint,
        delegate* unmanaged<nint, LFootageTrackView*, void>, LFootageVerdict> LFootageSelectionEntry;
    private readonly delegate* unmanaged<void*, byte*, ulong, nint, delegate* unmanaged<nint, LFootageTrackView*, void>,
        LFootageVerdict> LFootageResetEntry;

    private LFootageEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LFootageOpenEntry = (delegate* unmanaged<void*, char*, nuint, byte>)
            NativeLibrary.GetExport(lConductLibrary, "footage_entrance_open");
        LFootageCloseEntry = (delegate* unmanaged<void*, byte>)NativeLibrary.GetExport(lConductLibrary,
            "footage_entrance_close");
        LFootageReadEntry = (delegate* unmanaged<void*, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, ulong*, long*, byte>)
            NativeLibrary.GetExport(lConductLibrary, "footage_entrance_read");
        LFootageTrackEntry = (delegate* unmanaged<void*, byte*, nint,
            delegate* unmanaged<nint, LFootageTrackView*, void>, LFootageVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "footage_track_read");
        LFootageSelectionEntry = (delegate* unmanaged<void*, byte*, ulong, uint, byte, nint,
            delegate* unmanaged<nint, LFootageTrackView*, void>, LFootageVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "footage_track_set");
        LFootageResetEntry = (delegate* unmanaged<void*, byte*, ulong, nint,
            delegate* unmanaged<nint, LFootageTrackView*, void>, LFootageVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "footage_track_reset");
    }

    public static LFootageEntrance LFootageEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private delegate LFootageVerdict LFootageTrackAction(
        void* lConductSession,
        byte* lFootageBytes,
        nint lFootageContext,
        delegate* unmanaged<nint, LFootageTrackView*, void> lFootageSink);

    private sealed class LFootageTrackSlot
    {
        public ulong LFootageTrackOpening { get; set; }
        public bool LFootageTrackInheritance { get; set; }
        public LFootageTrack[] LFootageTrackList { get; set; } = [];
    }

    public byte LFootageEntranceOpen(string lFootagePath)
    {
        byte lFootageState = 0;
        lConductEntrance.LConductEntranceRun(lFootageSession =>
        {
            fixed (char* lFootageBuffer = lFootagePath)
            {
                lFootageState = LFootageOpenEntry(
                    lFootageSession, lFootageBuffer, nuint.CreateChecked(lFootagePath.Length));
            }
        });
        return lFootageState;
    }

    public byte LFootageEntranceClose()
    {
        byte lFootageState = 0;
        lConductEntrance.LConductEntranceRun(lFootageSession =>
            lFootageState = LFootageCloseEntry(lFootageSession));
        return lFootageState;
    }

    public LFootageReading LFootageEntranceRead()
    {
        LProseSlot lFootageSlot = new();
        using GCHandle<LProseSlot> lFootagePin = new(lFootageSlot);
        LFootageReading lFootageReading = default;
        lConductEntrance.LConductEntranceRun(lFootageSession =>
        {
            ulong lFootageOpening;
            long lFootageTicks;
            byte lFootageState = LFootageReadEntry(
                lFootageSession, GCHandle<LProseSlot>.ToIntPtr(lFootagePin),
                &LProseEntrance.LProseAccept, &lFootageOpening, &lFootageTicks);
            lFootageReading = new(lFootageSlot.LProseValue, lFootageState, lFootageOpening,
                TimeSpan.FromTicks(lFootageTicks));
        });
        return lFootageReading;
    }

    public LFootageTrackReading LFootageTrackRead(Guid lFootageTab) =>
        LFootageTrackRun(lFootageTab, (lConductSession, lFootageBytes, lFootageContext, lFootageSink) =>
            LFootageTrackEntry(
                lConductSession, lFootageBytes, lFootageContext, lFootageSink));

    public LFootageTrackReading LFootageTrackSet(
        Guid lFootageTab, ulong lFootageTrackOpening, uint lFootageTrackIndex, bool lFootageTrackSelection) =>
        LFootageTrackRun(lFootageTab, (lConductSession, lFootageBytes, lFootageContext, lFootageSink) =>
            LFootageSelectionEntry(
                lConductSession, lFootageBytes, lFootageTrackOpening, lFootageTrackIndex,
                Unsafe.BitCast<bool, byte>(lFootageTrackSelection), lFootageContext, lFootageSink));

    public LFootageTrackReading LFootageTrackReset(Guid lFootageTab, ulong lFootageTrackOpening) =>
        LFootageTrackRun(lFootageTab, (lConductSession, lFootageBytes, lFootageContext, lFootageSink) =>
            LFootageResetEntry(
                lConductSession, lFootageBytes, lFootageTrackOpening, lFootageContext, lFootageSink));

    private LFootageTrackReading LFootageTrackRun(Guid lFootageTab, LFootageTrackAction lFootageAction)
    {
        LFootageTrackSlot lFootageSlot = new();
        using GCHandle<LFootageTrackSlot> lFootagePin = new(lFootageSlot);
        LFootageVerdict lFootageVerdict = lConductEntrance.LConductTabRun(
            lFootageTab,
            (lConductSession, lFootageBytes) =>
                lFootageAction(
                    lConductSession, lFootageBytes, GCHandle<LFootageTrackSlot>.ToIntPtr(lFootagePin),
                    &LFootageTrackAccept));
        return new LFootageTrackReading(
            lFootageVerdict,
            lFootageSlot.LFootageTrackOpening,
            lFootageSlot.LFootageTrackInheritance,
            lFootageSlot.LFootageTrackList);
    }

    [UnmanagedCallersOnly]
    private static void LFootageTrackAccept(nint lFootageContext, LFootageTrackView* lFootageView)
    {
        LFootageTrackSlot lFootageSlot = GCHandle<LFootageTrackSlot>.FromIntPtr(lFootageContext).Target;
        lFootageSlot.LFootageTrackOpening = lFootageView->lFootageTrackOpening;
        lFootageSlot.LFootageTrackInheritance = lFootageView->lFootageTrackInheritance != 0;
        lFootageSlot.LFootageTrackList = LProseEntrance.LProseArrayRead<LFootageTrackItem, LFootageTrack>(
            lFootageView->lFootageTrackList, lFootageView->lFootageTrackCount, &LFootageItemRead);
    }

    private static LFootageTrack LFootageItemRead(LFootageTrackItem lFootageItem) =>
        new(
            lFootageItem.lFootageTrackIndex,
            lFootageItem.lFootageTrackStream,
            lFootageItem.lFootageCodingPresence != 0,
            LProseEntrance.LProseRead(lFootageItem.lFootageCodingBytes, lFootageItem.lFootageCodingLength),
            lFootageItem.lFootageTrackSelection != 0,
            lFootageItem.lFootageTrackAvailability != 0);
}

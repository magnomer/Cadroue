#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LSeismographEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LSeismographReadInput*, nint,
        delegate* unmanaged<nint, LSeismographStatus, ushort*, nuint, void>, LSeismographVerdict> LSeismographReadEntry;
    private readonly delegate* unmanaged<void*, byte*, LSeismographToggleState> LSeismographReadingEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, LSeismographVerdict> LSeismographSettingEntry;
    private readonly delegate* unmanaged<void*, byte*, LSeismographLane, LSeismographVerdict> LSeismographStartEntry;

    private LSeismographEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LSeismographReadEntry = (delegate* unmanaged<void*, LSeismographReadInput*, nint, delegate* unmanaged<nint,
            LSeismographStatus, ushort*, nuint, void>, LSeismographVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "seismograph_read");
        LSeismographReadingEntry = (delegate* unmanaged<void*, byte*, LSeismographToggleState>)
            NativeLibrary.GetExport(lConductLibrary, "seismograph_toggle_read");
        LSeismographSettingEntry = (delegate* unmanaged<void*, byte*, byte, LSeismographVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "seismograph_toggle_set");
        LSeismographStartEntry = (delegate* unmanaged<void*, byte*, LSeismographLane, LSeismographVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "seismograph_start");
    }

    public static LSeismographEntrance LSeismographEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private sealed class LSeismographReadingSlot
    {
        public LSeismographStatus LSeismographStatus { get; set; }
        public ushort[] LSeismographLevelList { get; set; } = [];
    }

    public LSeismographReading LSeismographEntranceRead(
        Guid lSeismographTab,
        LSeismographLane lSeismographLane,
        TimeSpan lSeismographOrigin,
        TimeSpan lSeismographLimit,
        uint lSeismographColumns)
    {
        LHourglassParts lSeismographOriginParts = LHourglassEntrance.LHourglassWrite(lSeismographOrigin);
        LHourglassParts lSeismographLimitParts = LHourglassEntrance.LHourglassWrite(lSeismographLimit);
        LSeismographReadingSlot lSeismographSlot = new();
        LSeismographVerdict lSeismographVerdict = default;
        using GCHandle<LSeismographReadingSlot> lSeismographHolder = new(lSeismographSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            LSeismographReadInput lSeismographInput = new()
            {
                lSeismographLane = lSeismographLane,
                lSeismographColumnCount = lSeismographColumns,
                lSeismographOrigin = new LHourglassPair
                {
                    lHourglassLowWord = lSeismographOriginParts.LHourglassLowWord,
                    lHourglassHighWord = lSeismographOriginParts.LHourglassHighWord
                },
                lSeismographLimit = new LHourglassPair
                {
                    lHourglassLowWord = lSeismographLimitParts.LHourglassLowWord,
                    lHourglassHighWord = lSeismographLimitParts.LHourglassHighWord
                }
            };
            LIdentityEntrance.LIdentityWrite(lSeismographTab, lSeismographInput.lSeismographTab);
            lSeismographVerdict = LSeismographReadEntry(
                lConductSession,
                &lSeismographInput,
                GCHandle<LSeismographReadingSlot>.ToIntPtr(lSeismographHolder),
                &LSeismographReadAccept);
        });
        return new LSeismographReading(
            lSeismographVerdict,
            lSeismographSlot.LSeismographStatus,
            lSeismographSlot.LSeismographLevelList);
    }

    public LSeismographToggleState LSeismographToggleRead(Guid lSeismographTab) =>
        lConductEntrance.LConductTabRun(lSeismographTab, (lConductSession, lIdentityBytes) =>
            LSeismographReadingEntry(lConductSession, lIdentityBytes));

    public LSeismographVerdict LSeismographToggleSet(Guid lSeismographTab, bool lSeismographFlag) =>
        lConductEntrance.LConductTabRun(lSeismographTab, (lConductSession, lIdentityBytes) =>
            LSeismographSettingEntry(
                lConductSession,
                lIdentityBytes,
                Unsafe.BitCast<bool, byte>(lSeismographFlag)));

    public LSeismographVerdict LSeismographEntranceStart(Guid lSeismographTab, LSeismographLane lSeismographLane) =>
        lConductEntrance.LConductTabRun(lSeismographTab, (lConductSession, lIdentityBytes) =>
            LSeismographStartEntry(lConductSession, lIdentityBytes, lSeismographLane));

    [UnmanagedCallersOnly]
    private static void LSeismographReadAccept(
        nint lSeismographContext,
        LSeismographStatus lSeismographStatus,
        ushort* lSeismographLevelPointer,
        nuint lSeismographLevelCount)
    {
        LSeismographReadingSlot lSeismographSlot =
            GCHandle<LSeismographReadingSlot>.FromIntPtr(lSeismographContext).Target;
        lSeismographSlot.LSeismographStatus = lSeismographStatus;
        lSeismographSlot.LSeismographLevelList =
            new ReadOnlySpan<ushort>(lSeismographLevelPointer, int.CreateChecked(lSeismographLevelCount)).ToArray();
    }
}

#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LMilestoneEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<
        void*,
        byte*,
        LHourglassPair*,
        LMilestoneDirection,
        LHourglassPair*,
        LMilestoneVerdict> LMilestoneResolveEntry;
    private readonly delegate* unmanaged<
        void*,
        byte*,
        LHourglassPair*,
        LHourglassPair*,
        byte,
        nint,
        delegate* unmanaged<nint, LMilestoneReadingSnapshot*, void>,
        void> LMilestoneBoundsEntry;

    private LMilestoneEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LMilestoneResolveEntry = (delegate* unmanaged<
            void*,
            byte*,
            LHourglassPair*,
            LMilestoneDirection,
            LHourglassPair*,
            LMilestoneVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "milestone_landing_resolve");
        LMilestoneBoundsEntry = (delegate* unmanaged<
            void*,
            byte*,
            LHourglassPair*,
            LHourglassPair*,
            byte,
            nint,
            delegate* unmanaged<nint, LMilestoneReadingSnapshot*, void>,
            void>)
            NativeLibrary.GetExport(lConductLibrary, "milestone_bounds_read");
    }

    public static LMilestoneEntrance LMilestoneEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LMilestoneLanding LMilestoneEntranceResolve(
        Guid lMilestoneTab,
        TimeSpan lMilestoneCursor,
        LMilestoneDirection lMilestoneDirection)
    {
        LHourglassParts lMilestoneParts = LHourglassEntrance.LHourglassWrite(lMilestoneCursor);
        LHourglassReading lMilestoneReading = default;
        LMilestoneVerdict lMilestoneVerdict = lConductEntrance.LConductTabRun(
            lMilestoneTab, (lConductSession, lIdentityBytes) =>
            {
                LHourglassPair lMilestoneCursorPair = new()
                {
                    lHourglassLowWord = lMilestoneParts.LHourglassLowWord,
                    lHourglassHighWord = lMilestoneParts.LHourglassHighWord
                };
                LHourglassPair lMilestoneTargetPair = default;
                LMilestoneVerdict lMilestoneResult = LMilestoneResolveEntry(
                    lConductSession,
                    lIdentityBytes,
                    &lMilestoneCursorPair,
                    lMilestoneDirection,
                    &lMilestoneTargetPair);
                lMilestoneReading = LHourglassEntrance.LHourglassRead(
                    lMilestoneTargetPair.lHourglassLowWord,
                    lMilestoneTargetPair.lHourglassHighWord);
                return lMilestoneResult;
            });
        return new LMilestoneLanding(lMilestoneVerdict, lMilestoneReading.LHourglassSpan);
    }

    public LMilestoneReading LMilestoneBoundsRead(
        Guid lMilestoneTab,
        TimeSpan lMilestoneOrigin,
        TimeSpan lMilestoneLimit,
        bool lMilestoneEntirety)
    {
        LHourglassParts lMilestoneOriginParts = LHourglassEntrance.LHourglassWrite(lMilestoneOrigin);
        LHourglassParts lMilestoneLimitParts = LHourglassEntrance.LHourglassWrite(lMilestoneLimit);
        LConductBox<LMilestoneReading> lMilestoneSlot = new();
        using GCHandle<LConductBox<LMilestoneReading>> lMilestonePin = new(lMilestoneSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lMilestoneTab, lIdentityBytes =>
            {
                LHourglassPair lMilestoneOriginPair = new()
                {
                    lHourglassLowWord = lMilestoneOriginParts.LHourglassLowWord,
                    lHourglassHighWord = lMilestoneOriginParts.LHourglassHighWord
                };
                LHourglassPair lMilestoneLimitPair = new()
                {
                    lHourglassLowWord = lMilestoneLimitParts.LHourglassLowWord,
                    lHourglassHighWord = lMilestoneLimitParts.LHourglassHighWord
                };
                LMilestoneBoundsEntry(
                    lConductSession,
                    lIdentityBytes,
                    &lMilestoneOriginPair,
                    &lMilestoneLimitPair,
                    Unsafe.BitCast<bool, byte>(lMilestoneEntirety),
                    GCHandle<LConductBox<LMilestoneReading>>.ToIntPtr(lMilestonePin),
                    &LMilestoneReadingAccept);
            }));
        return lMilestoneSlot.lConductValue!;
    }

    [UnmanagedCallersOnly]
    private static void LMilestoneReadingAccept(
        nint lMilestoneContext, LMilestoneReadingSnapshot* lMilestoneSnapshot)
    {
        ref readonly LMilestoneReadingSnapshot lMilestoneData = ref *lMilestoneSnapshot;
        ReadOnlySpan<LHourglassPair> lMilestoneAnchorSpan = new(
            lMilestoneData.lMilestoneAnchors, int.CreateChecked(lMilestoneData.lMilestoneAnchorsLength));
        TimeSpan[] lMilestoneAnchors = new TimeSpan[lMilestoneAnchorSpan.Length];
        var lMilestoneAnchorReader = lMilestoneAnchorSpan.GetEnumerator();
        foreach (ref TimeSpan lMilestoneAnchorResult in lMilestoneAnchors.AsSpan())
        {
            lMilestoneAnchorReader.MoveNext();
            ref readonly LHourglassPair lMilestoneAnchor = ref lMilestoneAnchorReader.Current;
            lMilestoneAnchorResult = LHourglassEntrance.LHourglassRead(
                lMilestoneAnchor.lHourglassLowWord, lMilestoneAnchor.lHourglassHighWord).LHourglassSpan;
        }

        ReadOnlySpan<LMilestoneRangePair> lMilestoneCoverageSpan = new(
            lMilestoneData.lMilestoneCoverage, int.CreateChecked(lMilestoneData.lMilestoneCoverageLength));
        LMilestoneRange[] lMilestoneCoverage = new LMilestoneRange[lMilestoneCoverageSpan.Length];
        var lMilestoneCoverageReader = lMilestoneCoverageSpan.GetEnumerator();
        foreach (ref LMilestoneRange lMilestoneCoverageResult in lMilestoneCoverage.AsSpan())
        {
            lMilestoneCoverageReader.MoveNext();
            ref readonly LMilestoneRangePair lMilestoneRange = ref lMilestoneCoverageReader.Current;
            lMilestoneCoverageResult = new LMilestoneRange(
                LHourglassEntrance.LHourglassRead(
                    lMilestoneRange.lMilestoneOriginTail, lMilestoneRange.lMilestoneOriginHead).LHourglassSpan,
                LHourglassEntrance.LHourglassRead(
                    lMilestoneRange.lMilestoneLimitTail, lMilestoneRange.lMilestoneLimitHead).LHourglassSpan);
        }

        GCHandle<LConductBox<LMilestoneReading>>.FromIntPtr(lMilestoneContext).Target.lConductValue =
            new LMilestoneReading(
                lMilestoneAnchors,
                lMilestoneCoverage);
    }
}

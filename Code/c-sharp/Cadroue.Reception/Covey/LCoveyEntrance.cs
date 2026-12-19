#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LCoveyEntrance
{
    private static readonly LCoveyGroup LCoveyEmptyGroup = new(Guid.Empty, string.Empty, []);
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LCoveyBoardView*, void>,
        LCoveyVerdict> LCoveyBoardEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyMatchMode, LCoveyVerdict> LCoveyCriterionEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, byte*, char*, nuint, char*, nuint*, nuint, nint,
        delegate* unmanaged<nint, LCoveyGroupItem*, void>, LCoveyVerdict> LCoveyCreateEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LCoveyVerdict> LCoveyDeleteEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, nuint, char*, nuint*, nuint, LCoveyVerdict>
        LCoveyInsertEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, byte*, char*, nuint, nuint, LCoveyVerdict>
        LCoveyMoveEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyMatchMode, LCoveyVerdict> LCoveyResolveEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyVerdict> LCoveySortEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, char*, nuint, LCoveyVerdict> LCoveyUpdateEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyMode, LCoveyVerdict> LCoveyModeEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyNaming, LCoveyVerdict> LCoveyNamingEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, char*, nuint, LCoveyVerdict> LCoveyRemoveEntry;
    private readonly delegate* unmanaged<void*, byte*, LCoveyVerdict> LCoveySyncEntry;

    private LCoveyEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LCoveyBoardEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LCoveyBoardView*,
            void>,
            LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_board_read");
        LCoveyCriterionEntry = (delegate* unmanaged<void*, byte*, LCoveyMatchMode, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_criterion_set");
        LCoveyCreateEntry = (delegate* unmanaged<void*, byte*, byte, byte*, char*, nuint, char*, nuint*, nuint, nint,
            delegate* unmanaged<nint, LCoveyGroupItem*, void>, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_create");
        LCoveyDeleteEntry = (delegate* unmanaged<void*, byte*, byte*, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_delete");
        LCoveyInsertEntry = (delegate* unmanaged<void*, byte*, byte*, nuint, char*, nuint*, nuint,
            LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_insert");
        LCoveyMoveEntry = (delegate* unmanaged<void*, byte*, byte*, byte*, char*, nuint, nuint, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_move");
        LCoveyResolveEntry = (delegate* unmanaged<void*, byte*, LCoveyMatchMode, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_resolve");
        LCoveySortEntry = (delegate* unmanaged<void*, byte*, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_sort");
        LCoveyUpdateEntry = (delegate* unmanaged<void*, byte*, byte*, char*, nuint, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_group_update");
        LCoveyModeEntry = (delegate* unmanaged<void*, byte*, LCoveyMode, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_mode_set");
        LCoveyNamingEntry = (delegate* unmanaged<void*, byte*, LCoveyNaming, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_naming_set");
        LCoveyRemoveEntry = (delegate* unmanaged<void*, byte*, byte*, char*, nuint, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_path_remove");
        LCoveySyncEntry = (delegate* unmanaged<void*, byte*, LCoveyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "covey_tab_sync");
    }

    public static LCoveyEntrance LCoveyEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private sealed class LCoveyBoardSlot
    {
        public LCoveyMode LCoveyBoardMode { get; set; }
        public LCoveyMatchMode LCoveyBoardCriterion { get; set; }
        public LCoveyNaming LCoveyBoardNaming { get; set; }
        public LCoveyGroup[] LCoveyBoardGroups { get; set; } = [];
    }

    public LCoveyBoard LCoveyBoardRead(Guid lCoveyTab)
    {
        LCoveyBoardSlot lCoveySlot = new();
        using GCHandle<LCoveyBoardSlot> lCoveyHolder = new(lCoveySlot);
        LCoveyVerdict lCoveyVerdict = lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveyBoardEntry(
                lConductSession,
                lCoveyBytes,
                GCHandle<LCoveyBoardSlot>.ToIntPtr(lCoveyHolder),
                &LCoveyBoardAccept));
        return new LCoveyBoard(
            lCoveyVerdict,
            lCoveySlot.LCoveyBoardMode,
            lCoveySlot.LCoveyBoardCriterion,
            lCoveySlot.LCoveyBoardNaming,
            lCoveySlot.LCoveyBoardGroups);
    }

    public LCoveyGroupReply LCoveyGroupCreate(
        Guid lCoveyTab,
        bool lCoveyPresence,
        Guid lCoveySource,
        string lCoveyName,
        ReadOnlySpan<string> lCoveyPaths)
    {
        LConductBox<LCoveyGroup> lCoveySlot = new() { lConductValue = LCoveyEmptyGroup };
        using GCHandle<LConductBox<LCoveyGroup>> lCoveyHolder = new(lCoveySlot);
        LCoveyVerdict lCoveyVerdict = lConductEntrance.LConductPathsRun(lCoveyTab, lCoveyPaths,
            (lConductSession, lCoveyBytes, lCoveyUnits, lCoveyLengths, lCoveyCount) =>
                LIdentityEntrance.LIdentityRun(lCoveySource, lCoveySourceBytes =>
                {
                    fixed (char* lCoveyNameUnits = lCoveyName)
                    {
                        return LCoveyCreateEntry(
                            lConductSession,
                            lCoveyBytes,
                            Unsafe.BitCast<bool, byte>(lCoveyPresence),
                            lCoveySourceBytes,
                            lCoveyNameUnits,
                            nuint.CreateChecked(lCoveyName.Length),
                            lCoveyUnits,
                            lCoveyLengths,
                            lCoveyCount,
                            GCHandle<LConductBox<LCoveyGroup>>.ToIntPtr(lCoveyHolder),
                            &LCoveyGroupAccept);
                    }
                }));
        return new LCoveyGroupReply(lCoveyVerdict, lCoveySlot.lConductValue!);
    }

    public LCoveyVerdict LCoveyGroupInsert(
        Guid lCoveyTab,
        Guid lCoveyGroup,
        nuint lCoveyIndex,
        ReadOnlySpan<string> lCoveyPaths) =>
        lConductEntrance.LConductPathsRun(lCoveyTab, lCoveyPaths,
            (lConductSession, lCoveyBytes, lCoveyUnits, lCoveyLengths, lCoveyCount) =>
                LIdentityEntrance.LIdentityRun(lCoveyGroup, lCoveyGroupBytes =>
                    LCoveyInsertEntry(
                        lConductSession,
                        lCoveyBytes,
                        lCoveyGroupBytes,
                        lCoveyIndex,
                        lCoveyUnits,
                        lCoveyLengths,
                        lCoveyCount)));

    public LCoveyVerdict LCoveyGroupMove(
        Guid lCoveyTab,
        Guid lCoveySource,
        Guid lCoveyTarget,
        string lCoveyPath,
        nuint lCoveyIndex) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LIdentityEntrance.LIdentityRun(lCoveySource, lCoveySourceBytes =>
                LIdentityEntrance.LIdentityRun(lCoveyTarget, lCoveyTargetBytes =>
                {
                    fixed (char* lCoveyUnits = lCoveyPath)
                    {
                        return LCoveyMoveEntry(
                            lConductSession,
                            lCoveyBytes,
                            lCoveySourceBytes,
                            lCoveyTargetBytes,
                            lCoveyUnits,
                            nuint.CreateChecked(lCoveyPath.Length),
                            lCoveyIndex);
                    }
                })));

    public LCoveyVerdict LCoveyGroupUpdate(Guid lCoveyTab, Guid lCoveyGroup, string lCoveyName) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LIdentityEntrance.LIdentityRun(lCoveyGroup, lCoveyGroupBytes =>
            {
                fixed (char* lCoveyUnits = lCoveyName)
                {
                    return LCoveyUpdateEntry(
                        lConductSession,
                        lCoveyBytes,
                        lCoveyGroupBytes,
                        lCoveyUnits,
                        nuint.CreateChecked(lCoveyName.Length));
                }
            }));

    public LCoveyVerdict LCoveyGroupDelete(Guid lCoveyTab, Guid lCoveyGroup) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LIdentityEntrance.LIdentityRun(lCoveyGroup, lCoveyGroupBytes =>
                LCoveyDeleteEntry(lConductSession, lCoveyBytes, lCoveyGroupBytes)));

    public LCoveyVerdict LCoveyPathRemove(Guid lCoveyTab, Guid lCoveyGroup, string lCoveyPath) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LIdentityEntrance.LIdentityRun(lCoveyGroup, lCoveyGroupBytes =>
            {
                fixed (char* lCoveyUnits = lCoveyPath)
                {
                    return LCoveyRemoveEntry(
                        lConductSession,
                        lCoveyBytes,
                        lCoveyGroupBytes,
                        lCoveyUnits,
                        nuint.CreateChecked(lCoveyPath.Length));
                }
            }));

    public LCoveyVerdict LCoveyModeSet(Guid lCoveyTab, LCoveyMode lCoveyMode) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveyModeEntry(lConductSession, lCoveyBytes, lCoveyMode));

    public LCoveyVerdict LCoveyCriterionSet(Guid lCoveyTab, LCoveyMatchMode lCoveyCriterion) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveyCriterionEntry(lConductSession, lCoveyBytes, lCoveyCriterion));

    public LCoveyVerdict LCoveyNamingSet(Guid lCoveyTab, LCoveyNaming lCoveyNaming) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveyNamingEntry(lConductSession, lCoveyBytes, lCoveyNaming));

    public LCoveyVerdict LCoveyGroupResolve(Guid lCoveyTab, LCoveyMatchMode lCoveyCriterion) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveyResolveEntry(lConductSession, lCoveyBytes, lCoveyCriterion));

    public LCoveyVerdict LCoveyGroupSort(Guid lCoveyTab) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveySortEntry(lConductSession, lCoveyBytes));

    public LCoveyVerdict LCoveyTabSync(Guid lCoveyTab) =>
        lConductEntrance.LConductTabRun(lCoveyTab, (lConductSession, lCoveyBytes) =>
            LCoveySyncEntry(lConductSession, lCoveyBytes));

    [UnmanagedCallersOnly]
    private static void LCoveyBoardAccept(nint lCoveyContext, LCoveyBoardView* lCoveyView)
    {
        LCoveyBoardSlot lCoveySlot = GCHandle<LCoveyBoardSlot>.FromIntPtr(lCoveyContext).Target;
        lCoveySlot.LCoveyBoardMode = lCoveyView->lCoveyBoardMode;
        lCoveySlot.LCoveyBoardCriterion = lCoveyView->lCoveyBoardCriterion;
        lCoveySlot.LCoveyBoardNaming = lCoveyView->lCoveyBoardNaming;
        lCoveySlot.LCoveyBoardGroups = LProseEntrance.LProseArrayRead<LCoveyGroupItem, LCoveyGroup>(
            lCoveyView->lCoveyBoardGroups, lCoveyView->lCoveyGroupCount, &LCoveyGroupRead);
    }

    [UnmanagedCallersOnly]
    private static void LCoveyGroupAccept(nint lCoveyContext, LCoveyGroupItem* lCoveyItem)
    {
        GCHandle<LConductBox<LCoveyGroup>>.FromIntPtr(lCoveyContext).Target.lConductValue =
            LCoveyGroupRead(*lCoveyItem);
    }

    private static LCoveyGroup LCoveyGroupRead(LCoveyGroupItem lCoveyItem)
    {
        return new LCoveyGroup(
            LIdentityEntrance.LIdentityRead(lCoveyItem.lCoveyGroupId),
            LProseEntrance.LProseRead(lCoveyItem.lCoveyNameBytes, lCoveyItem.lCoveyNameLength),
            LProseEntrance.LProseArrayRead(lCoveyItem.lCoveyGroupPaths, lCoveyItem.lCoveyPathCount));
    }
}

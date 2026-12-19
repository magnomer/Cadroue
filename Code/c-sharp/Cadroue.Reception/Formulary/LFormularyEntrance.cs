#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LFormularyEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LFormularyInput*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LFormularyVerdict> LFormularyGateEntry;
    private readonly delegate* unmanaged<void*, byte*, nint,
        delegate* unmanaged<nint, LFormularySnapshot*, void>, void> LFormularyReadEntry;

    private LFormularyEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LFormularyGateEntry = (delegate* unmanaged<void*, LFormularyInput*, nint, delegate* unmanaged<nint, byte*,
            nuint, void>, LFormularyVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "formulary_gate_run");
        LFormularyReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LFormularySnapshot*,
            void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "formulary_tab_read");
    }

    public static LFormularyEntrance LFormularyEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LFormularySelectOrder = 0;
    private const byte LFormularyCreateOrder = 1;
    private const byte LFormularyDeleteOrder = 2;
    private const byte LFormularyApplyOrder = 3;
    private const byte LFormularyUpdateOrder = 4;
    private const byte LFormularyExportOrder = 5;
    private const byte LFormularyImportOrder = 6;
    private const byte LFormularyMoveOrder = 7;
    private const byte LFormularyRelativeOrder = 8;

    public LFormularyView LFormularyTabRead(Guid lFormularyTab)
    {
        LConductBox<LFormularyView> lFormularySlot = new();
        using GCHandle<LConductBox<LFormularyView>> lFormularyPin = new(lFormularySlot);
        lConductEntrance.LConductTabRun(lFormularyTab, (lConductSession, lFormularyBytes) =>
        {
            LFormularyReadEntry(
                lConductSession,
                lFormularyBytes,
                GCHandle<LConductBox<LFormularyView>>.ToIntPtr(lFormularyPin),
                &LFormularyViewAccept);
            return 0;
        });
        return lFormularySlot.lConductValue!;
    }

    public LFormularyReply LFormularyTabSelect(Guid lFormularyTab, ulong lFormularyTarget) =>
        LFormularyGateRun(
            LFormularySelectOrder, 0, 0, lFormularyTab, lFormularyTarget, 0, string.Empty, [], []);

    public LFormularyReply LFormularyPresetCreate(Guid lFormularyTab) =>
        LFormularyGateRun(
            LFormularyCreateOrder, 0, 0, lFormularyTab, 0, 0, string.Empty, [], []);

    public LFormularyReply LFormularyPresetDelete(Guid lFormularyTab, ulong lFormularyTarget) =>
        LFormularyGateRun(
            LFormularyDeleteOrder, 0, 0, lFormularyTab, lFormularyTarget, 0, string.Empty, [], []);

    public LFormularyReply LFormularyCardApply(
        Guid lFormularyTab, ulong lFormularyTarget, byte lFormularyGesture) =>
        LFormularyGateRun(
            LFormularyApplyOrder, lFormularyGesture, 0, lFormularyTab, lFormularyTarget, 0, string.Empty, [], []);

    public LFormularyReply LFormularyPresetUpdate(
        Guid lFormularyTab, ulong lFormularyTarget, string lFormularyLabel) =>
        LFormularyGateRun(
            LFormularyUpdateOrder, 0, 0, lFormularyTab, lFormularyTarget, 0, lFormularyLabel, [], []);

    public LFormularyReply LFormularyPresetExport(
        Guid lFormularyTab, ulong lFormularyTarget, string lFormularyPath) =>
        LFormularyGateRun(
            LFormularyExportOrder, 0, 0, lFormularyTab, lFormularyTarget, 0, lFormularyPath, [], []);

    public LFormularyReply LFormularyPresetImport(Guid lFormularyTab, string lFormularyPath) =>
        LFormularyGateRun(
            LFormularyImportOrder, 0, 0, lFormularyTab, 0, 0, lFormularyPath, [], []);

    public LFormularyReply LFormularyPresetMove(
        Guid lFormularyTab,
        ulong lFormularyTarget,
        nuint lFormularyPosition,
        ReadOnlySpan<ulong> lFormularyOrder) =>
        LFormularyGateRun(
            LFormularyMoveOrder, 0, 0, lFormularyTab, lFormularyTarget,
            lFormularyPosition, string.Empty, [], lFormularyOrder);

    public LFormularyReply LFormularyRelativeMove(
        Guid lFormularyTab,
        ulong lFormularyTarget,
        int lFormularyDirection,
        ReadOnlySpan<ulong> lFormularyEligibility,
        ReadOnlySpan<ulong> lFormularyOrder) =>
        LFormularyGateRun(
            LFormularyRelativeOrder, 0, lFormularyDirection, lFormularyTab, lFormularyTarget,
            0, string.Empty, lFormularyEligibility, lFormularyOrder);

    private LFormularyReply LFormularyGateRun(
        byte lFormularyKind,
        byte lFormularyGesture,
        int lFormularyDirection,
        Guid lFormularyTab,
        ulong lFormularyTarget,
        nuint lFormularyPosition,
        string lFormularyPayload,
        ReadOnlySpan<ulong> lFormularyEligibility,
        ReadOnlySpan<ulong> lFormularyOrder)
    {
        LProseSlot lProseSlot = new();
        LFormularyVerdict lFormularyVerdict;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        fixed (char* lFormularyPayloadBuffer = lFormularyPayload)
        fixed (ulong* lFormularyEligibilityBuffer = lFormularyEligibility)
        fixed (ulong* lFormularyOrderBuffer = lFormularyOrder)
        {
            char* lFormularyPayloadPointer = lFormularyPayloadBuffer;
            nuint lFormularyPayloadLength = nuint.CreateChecked(lFormularyPayload.Length);
            ulong* lFormularyEligibilityPointer = lFormularyEligibilityBuffer;
            nuint lFormularyEligibilityLength = nuint.CreateChecked(lFormularyEligibility.Length);
            ulong* lFormularyOrderPointer = lFormularyOrderBuffer;
            nuint lFormularyOrderLength = nuint.CreateChecked(lFormularyOrder.Length);
            lFormularyVerdict = lConductEntrance.LConductTabRun(lFormularyTab, (lConductSession, lFormularyBytes) =>
            {
                LFormularyInput lFormularyInput = new()
                {
                    lFormularyKind = lFormularyKind,
                    lFormularyGesture = lFormularyGesture,
                    lFormularyDirection = lFormularyDirection,
                    lFormularyTab = lFormularyBytes,
                    lFormularyTarget = lFormularyTarget,
                    lFormularyPosition = lFormularyPosition,
                    lFormularyPayload = lFormularyPayloadPointer,
                    lFormularyPayloadLength = lFormularyPayloadLength,
                    lFormularyEligibility = lFormularyEligibilityPointer,
                    lFormularyEligibilityLength = lFormularyEligibilityLength,
                    lFormularyOrder = lFormularyOrderPointer,
                    lFormularyOrderLength = lFormularyOrderLength
                };
                return LFormularyGateEntry(
                    lConductSession, &lFormularyInput,
                    GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept);
            });
        }
        return new LFormularyReply(lFormularyVerdict, lProseSlot.LProseValue);
    }

    [UnmanagedCallersOnly]
    private static void LFormularyViewAccept(nint lFormularyContext, LFormularySnapshot* lFormularySnapshot)
    {
        ref readonly LFormularySnapshot lFormularyData = ref *lFormularySnapshot;
        ReadOnlySpan<LFormularyGroupSnapshot> lFormularyGroupSpan =
            new(lFormularyData.lFormularyGroups, int.CreateChecked(lFormularyData.lFormularyGroupsLength));
        LFormularyGroup[] lFormularyGroups = new LFormularyGroup[lFormularyGroupSpan.Length];
        var lFormularyGroupReader = lFormularyGroupSpan.GetEnumerator();
        foreach (ref LFormularyGroup lFormularyGroupResult in lFormularyGroups.AsSpan())
        {
            lFormularyGroupReader.MoveNext();
            ref readonly LFormularyGroupSnapshot lFormularyGroup = ref lFormularyGroupReader.Current;
            ReadOnlySpan<LFormularyPresetSnapshot> lFormularyPresetSpan =
                new(lFormularyGroup.lFormularyPresets, int.CreateChecked(lFormularyGroup.lFormularyPresetsLength));
            LFormularyPreset[] lFormularyPresets = new LFormularyPreset[lFormularyPresetSpan.Length];
            var lFormularyPresetReader = lFormularyPresetSpan.GetEnumerator();
            foreach (ref LFormularyPreset lFormularyPresetResult in lFormularyPresets.AsSpan())
            {
                lFormularyPresetReader.MoveNext();
                ref readonly LFormularyPresetSnapshot lFormularyPreset = ref lFormularyPresetReader.Current;
                ReadOnlySpan<LFormularyAbility> lFormularyAbilitySpan = new(
                    lFormularyPreset.lFormularyAbilities,
                    int.CreateChecked(lFormularyPreset.lFormularyAbilitiesLength));
                lFormularyPresetResult = new LFormularyPreset(
                    lFormularyPreset.lFormularyIdentifier,
                    LProseEntrance.LProseRead(
                        lFormularyPreset.lFormularyNameBytes, lFormularyPreset.lFormularyNameLength),
                    LProseEntrance.LProseRead(
                        lFormularyPreset.lFormularyLabelBytes, lFormularyPreset.lFormularyLabelLength),
                    lFormularyPreset.lFormularyOrigin,
                    lFormularyPreset.lFormularyModification != 0,
                    lFormularyPreset.lFormularySupport != 0,
                    lFormularyAbilitySpan.ToArray(),
                    lFormularyPreset.lFormularyHindrancePresence != 0);
            }

            lFormularyGroupResult = new LFormularyGroup(
                lFormularyGroup.lFormularyNamePresence != 0,
                LProseEntrance.LProseRead(lFormularyGroup.lFormularyNameBytes, lFormularyGroup.lFormularyNameLength),
                lFormularyGroup.lFormularyOrigin,
                lFormularyPresets);
        }

        GCHandle<LConductBox<LFormularyView>>.FromIntPtr(lFormularyContext).Target.lConductValue = new LFormularyView(
            lFormularyData.lFormularyVerdict,
            LProseEntrance.LProseRead(lFormularyData.lFormularyDetailBytes, lFormularyData.lFormularyDetailLength),
            lFormularyData.lFormularyIdentifier,
            LProseEntrance.LProseRead(
                lFormularyData.lFormularySelectionBytes, lFormularyData.lFormularySelectionLength),
            new LFormularySummary(
                LProseEntrance.LProseRead(
                    lFormularyData.lFormularyContainerBytes, lFormularyData.lFormularyContainerLength),
                LProseEntrance.LProseRead(lFormularyData.lFormularyVideoBytes, lFormularyData.lFormularyVideoLength),
                LProseEntrance.LProseRead(lFormularyData.lFormularyAudioBytes, lFormularyData.lFormularyAudioLength),
                LProseEntrance.LProseRead(lFormularyData.lFormularyOutputBytes, lFormularyData.lFormularyOutputLength)),
            lFormularyData.lFormularyBlockage != 0,
            lFormularyGroups);
    }
}

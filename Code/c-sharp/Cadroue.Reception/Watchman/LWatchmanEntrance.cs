#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LWatchmanEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LWatchmanInput*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LWatchmanVerdict> LWatchmanGateEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, nint,
        delegate* unmanaged<nint, LWatchmanSnapshot*, void>, void> LWatchmanReadEntry;

    private LWatchmanEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LWatchmanGateEntry = (delegate* unmanaged<void*, LWatchmanInput*, nint, delegate* unmanaged<nint,
            byte*, nuint, void>, LWatchmanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "watchman_gate_run");
        LWatchmanReadEntry = (delegate* unmanaged<void*, byte*, char*, nuint, nint, delegate* unmanaged<nint,
            LWatchmanSnapshot*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "watchman_read");
    }

    public static LWatchmanEntrance LWatchmanEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LWatchmanActivationOrder = 0;
    private const byte LWatchmanPersistenceOrder = 1;
    private const byte LWatchmanSlotOrder = 2;
    private const byte LWatchmanPayloadOrder = 3;
    private const byte LWatchmanSettingOrder = 4;
    private const byte LWatchmanColorOrder = 5;
    private const byte LWatchmanToggleOrder = 6;

    public LWatchmanView LWatchmanEntranceRead(Guid lWatchmanTab, string lWatchmanStage)
    {
        LConductBox<LWatchmanView> lWatchmanSlot = new();
        using GCHandle<LConductBox<LWatchmanView>> lWatchmanPin = new(lWatchmanSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lWatchmanTab, lIdentityBytes =>
            {
                fixed (char* lWatchmanStageBuffer = lWatchmanStage)
                    LWatchmanReadEntry(
                        lConductSession, lIdentityBytes, lWatchmanStageBuffer,
                        nuint.CreateChecked(lWatchmanStage.Length),
                        GCHandle<LConductBox<LWatchmanView>>.ToIntPtr(lWatchmanPin),
                        &LWatchmanViewAccept);
            }));
        return lWatchmanSlot.lConductValue!;
    }

    public LWatchmanReply LWatchmanEntranceEnable(
        Guid lWatchmanTab, string lWatchmanStage, bool lWatchmanValue) =>
        LWatchmanGateRun(
            LWatchmanActivationOrder, lWatchmanTab, lWatchmanValue,
            lWatchmanStage, string.Empty, string.Empty, 0, 0, 0);

    public LWatchmanReply LWatchmanEntrancePersist(Guid lWatchmanTab, bool lWatchmanValue) =>
        LWatchmanGateRun(
            LWatchmanPersistenceOrder, lWatchmanTab, lWatchmanValue,
            string.Empty, string.Empty, string.Empty, 0, 0, 0);

    public LWatchmanReply LWatchmanSlotSet(
        Guid lWatchmanTab, string lWatchmanStage, string lWatchmanSlot,
        bool lWatchmanPresence, double lWatchmanValue) =>
        LWatchmanGateRun(
            LWatchmanSlotOrder, lWatchmanTab, lWatchmanPresence,
            lWatchmanStage, lWatchmanSlot, string.Empty, lWatchmanValue, 0, 0);

    public LWatchmanReply LWatchmanSlotUpdate(
        Guid lWatchmanTab, string lWatchmanStage, string lWatchmanSlot, string lWatchmanPayload) =>
        LWatchmanGateRun(
            LWatchmanPayloadOrder, lWatchmanTab, false,
            lWatchmanStage, lWatchmanSlot, lWatchmanPayload, 0, 0, 0);

    public LWatchmanReply LWatchmanSettingSelect(
        Guid lWatchmanTab, string lWatchmanStage, string lWatchmanList, string lWatchmanOption) =>
        LWatchmanGateRun(
            LWatchmanSettingOrder, lWatchmanTab, false,
            lWatchmanStage, lWatchmanList, lWatchmanOption, 0, 0, 0);

    public LWatchmanReply LWatchmanColorAdjust(
        Guid lWatchmanTab, double lWatchmanHue, double lWatchmanSaturation, double lWatchmanBrightness) =>
        LWatchmanGateRun(
            LWatchmanColorOrder, lWatchmanTab, false,
            string.Empty, string.Empty, string.Empty,
            lWatchmanHue, lWatchmanSaturation, lWatchmanBrightness);

    public LWatchmanReply LWatchmanEntranceToggle(Guid lWatchmanTab) =>
        LWatchmanGateRun(
            LWatchmanToggleOrder, lWatchmanTab, false,
            string.Empty, string.Empty, string.Empty, 0, 0, 0);

    private LWatchmanReply LWatchmanGateRun(
        byte lWatchmanKind, Guid lWatchmanTab, bool lWatchmanFlag,
        string lWatchmanStage, string lWatchmanSlot, string lWatchmanPayload,
        double lWatchmanHue, double lWatchmanSaturation, double lWatchmanBrightness)
    {
        LProseSlot lProseSlot = new();
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        LWatchmanVerdict lWatchmanVerdict = lConductEntrance.LConductTabRun(
            lWatchmanTab, (lConductSession, lIdentityBytes) =>
            {
                fixed (char* lWatchmanStageBuffer = lWatchmanStage)
                fixed (char* lWatchmanSlotBuffer = lWatchmanSlot)
                fixed (char* lWatchmanPayloadBuffer = lWatchmanPayload)
                {
                    LWatchmanInput lWatchmanInput = new()
                    {
                        lWatchmanKind = lWatchmanKind,
                        lWatchmanFlag = Unsafe.BitCast<bool, byte>(lWatchmanFlag),
                        lWatchmanTab = lIdentityBytes,
                        lWatchmanStage = lWatchmanStageBuffer,
                        lWatchmanStageLength = nuint.CreateChecked(lWatchmanStage.Length),
                        lWatchmanSlot = lWatchmanSlotBuffer,
                        lWatchmanSlotLength = nuint.CreateChecked(lWatchmanSlot.Length),
                        lWatchmanPayload = lWatchmanPayloadBuffer,
                        lWatchmanPayloadLength = nuint.CreateChecked(lWatchmanPayload.Length),
                        lWatchmanHue = lWatchmanHue,
                        lWatchmanSaturation = lWatchmanSaturation,
                        lWatchmanBrightness = lWatchmanBrightness
                    };
                    return LWatchmanGateEntry(
                        lConductSession, &lWatchmanInput,
                        GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept);
                }
            });
        return new LWatchmanReply(lWatchmanVerdict, lProseSlot.LProseValue);
    }

    [UnmanagedCallersOnly]
    private static void LWatchmanViewAccept(nint lWatchmanContext, LWatchmanSnapshot* lWatchmanSnapshot)
    {
        ref readonly LWatchmanSnapshot lWatchmanData = ref *lWatchmanSnapshot;
        ReadOnlySpan<LWatchmanFieldSnapshot> lWatchmanFieldSpan =
            new(lWatchmanData.lWatchmanFields, int.CreateChecked(lWatchmanData.lWatchmanFieldsLength));
        LWatchmanField[] lWatchmanFields = new LWatchmanField[lWatchmanFieldSpan.Length];
        var lWatchmanFieldReader = lWatchmanFieldSpan.GetEnumerator();
        foreach (ref LWatchmanField lWatchmanFieldResult in lWatchmanFields.AsSpan())
        {
            lWatchmanFieldReader.MoveNext();
            ref readonly LWatchmanFieldSnapshot lWatchmanField = ref lWatchmanFieldReader.Current;
            lWatchmanFieldResult = new LWatchmanField(
                LProseEntrance.LProseRead(lWatchmanField.lWatchmanNameBytes, lWatchmanField.lWatchmanNameLength),
                lWatchmanField.lWatchmanValue,
                lWatchmanField.lWatchmanMinimum,
                lWatchmanField.lWatchmanMaximum);
        }

        ReadOnlySpan<LWatchmanProfileSnapshot> lWatchmanProfileSpan =
            new(lWatchmanData.lWatchmanProfiles, int.CreateChecked(lWatchmanData.lWatchmanProfilesLength));
        string[] lWatchmanProfiles = new string[lWatchmanProfileSpan.Length];
        var lWatchmanProfileReader = lWatchmanProfileSpan.GetEnumerator();
        foreach (ref string lWatchmanProfileResult in lWatchmanProfiles.AsSpan())
        {
            lWatchmanProfileReader.MoveNext();
            ref readonly LWatchmanProfileSnapshot lWatchmanProfile = ref lWatchmanProfileReader.Current;
            lWatchmanProfileResult = LProseEntrance.LProseRead(
                lWatchmanProfile.lWatchmanProfileBytes, lWatchmanProfile.lWatchmanProfileLength);
        }

        GCHandle<LConductBox<LWatchmanView>>.FromIntPtr(lWatchmanContext).Target.lConductValue = new LWatchmanView(
            lWatchmanData.lWatchmanPresence != 0,
            lWatchmanData.lWatchmanFractionPresence != 0,
            lWatchmanData.lWatchmanFraction,
            lWatchmanData.lWatchmanPersistence != 0,
            lWatchmanData.lWatchmanReadiness != 0,
            lWatchmanData.lWatchmanRestriction != 0,
            lWatchmanData.lWatchmanActivation != 0,
            lWatchmanData.lWatchmanMode,
            LProseEntrance.LProseRead(lWatchmanData.lWatchmanProfileBytes, lWatchmanData.lWatchmanProfileLength),
            lWatchmanData.lWatchmanColorPresence != 0,
            lWatchmanData.lWatchmanHue,
            lWatchmanData.lWatchmanSaturation,
            lWatchmanData.lWatchmanBrightness,
            lWatchmanFields,
            lWatchmanProfiles);
    }
}

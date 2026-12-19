#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LForemanEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LForemanGateInput*, LForemanGateReply*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LForemanVerdict> LForemanGateEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LForemanStatusView*, void>, void>
        LForemanStatusEntry;

    private LForemanEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LForemanGateEntry = (delegate* unmanaged<void*, LForemanGateInput*, LForemanGateReply*, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LForemanVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "foreman_gate_run");
        LForemanStatusEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LForemanStatusView*,
            void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "foreman_status_read");
    }

    public static LForemanEntrance LForemanEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LForemanOverview LForemanStatusRead(Guid lForemanStation)
    {
        LConductBox<LForemanOverview> lForemanSlot = new();
        using GCHandle<LConductBox<LForemanOverview>> lForemanPin = new(lForemanSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lForemanStation, lForemanBytes =>
                LForemanStatusEntry(
                    lConductSession,
                    lForemanBytes,
                    GCHandle<LConductBox<LForemanOverview>>.ToIntPtr(lForemanPin),
                    &LForemanStatusAccept)));
        return lForemanSlot.lConductValue!;
    }

    public LForemanGateAnswer LForemanEntranceStart(Guid lForemanStation) =>
        LForemanStationRun(LForemanOrder.LForemanStartOrder, lForemanStation, false, 0);

    public LForemanGateAnswer LForemanEntrancePause(Guid lForemanStation) =>
        LForemanStationRun(LForemanOrder.LForemanPauseOrder, lForemanStation, false, 0);

    public LForemanGateAnswer LForemanEntranceStop(Guid lForemanStation) =>
        LForemanStationRun(LForemanOrder.LForemanStopOrder, lForemanStation, false, 0);

    public LForemanGateAnswer LForemanEntranceCancel(
        Guid lForemanStation,
        bool lForemanPresence,
        ulong lForemanStamp) =>
        LForemanStationRun(LForemanOrder.LForemanCancelOrder, lForemanStation, lForemanPresence, lForemanStamp);

    public LForemanGateAnswer LForemanBoardClear(Guid lForemanTab, bool lForemanConfirmation) =>
        LForemanStationRun(LForemanOrder.LForemanBoardOrder, lForemanTab, lForemanConfirmation, 0);

    public LForemanGateAnswer LForemanDoneClear(Guid lForemanTab, bool lForemanConfirmation) =>
        LForemanStationRun(LForemanOrder.LForemanDoneOrder, lForemanTab, lForemanConfirmation, 0);

    public LForemanGateAnswer LForemanSelectionRemove(Guid lForemanStation) =>
        LForemanStationRun(LForemanOrder.LForemanSelectionOrder, lForemanStation, false, 0);

    public LForemanGateAnswer LForemanBatchRemove(
        Guid lForemanTab,
        Guid lForemanBatch,
        bool lForemanConfirmation) =>
        LForemanWorkRun(LForemanOrder.LForemanBatchOrder, lForemanTab, lForemanBatch, lForemanConfirmation);

    public LForemanGateAnswer LForemanWorkReset(Guid lForemanTab, Guid lForemanItem) =>
        LForemanWorkRun(LForemanOrder.LForemanResetOrder, lForemanTab, lForemanItem, false);

    public LForemanGateAnswer LForemanWorkCancel(Guid lForemanTab, Guid lForemanItem) =>
        LForemanWorkRun(LForemanOrder.LForemanRecallOrder, lForemanTab, lForemanItem, false);

    private LForemanGateAnswer LForemanWorkRun(
        LForemanOrder lForemanOrder, Guid lForemanTab, Guid lForemanItem, bool lForemanConfirmation)
    {
        LForemanGateInput lForemanInput = new()
        {
            lForemanOrder = lForemanOrder,
            lForemanFlag = Unsafe.BitCast<bool, byte>(lForemanConfirmation)
        };
        LIdentityEntrance.LIdentityWrite(lForemanTab, lForemanInput.lForemanTarget);
        LIdentityEntrance.LIdentityWrite(lForemanItem, lForemanInput.lForemanItem);
        return LForemanGateRun(ref lForemanInput);
    }

    public LForemanGateAnswer LForemanSharingSet(bool lForemanFlag)
    {
        LForemanGateInput lForemanInput = new()
        {
            lForemanOrder = LForemanOrder.LForemanSharingOrder,
            lForemanFlag = Unsafe.BitCast<bool, byte>(lForemanFlag)
        };
        return LForemanGateRun(ref lForemanInput);
    }

    public LForemanGateAnswer LForemanAutoSet(Guid lForemanStation, bool lForemanFlag) =>
        LForemanStationRun(LForemanOrder.LForemanAutoOrder, lForemanStation, lForemanFlag, 0);

    private LForemanGateAnswer LForemanStationRun(
        LForemanOrder lForemanOrder,
        Guid lForemanTarget,
        bool lForemanFlag,
        ulong lForemanStamp)
    {
        LForemanGateInput lForemanInput = new()
        {
            lForemanOrder = lForemanOrder,
            lForemanFlag = Unsafe.BitCast<bool, byte>(lForemanFlag),
            lForemanStamp = lForemanStamp
        };
        LIdentityEntrance.LIdentityWrite(lForemanTarget, lForemanInput.lForemanTarget);
        return LForemanGateRun(ref lForemanInput);
    }

    private LForemanGateAnswer LForemanGateRun(ref LForemanGateInput lForemanInput)
    {
        LForemanGateInput lForemanPacket = lForemanInput;
        LForemanGateReply lForemanReply = default;
        LForemanVerdict lForemanVerdict = default;
        LProseSlot lForemanDetail = new();
        using GCHandle<LProseSlot> lForemanPin = new(lForemanDetail);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            LForemanGateInput lForemanPayload = lForemanPacket;
            LForemanGateReply lForemanOutput = default;
            lForemanVerdict = LForemanGateEntry(
                lConductSession,
                &lForemanPayload,
                &lForemanOutput,
                GCHandle<LProseSlot>.ToIntPtr(lForemanPin),
                &LProseEntrance.LProseAccept);
            lForemanReply = lForemanOutput;
        });
        return new LForemanGateAnswer
        {
            LForemanVerdict = lForemanVerdict,
            LForemanStamp = lForemanReply.lForemanStamp,
            LForemanCount = lForemanReply.lForemanCount,
            LForemanTotal = lForemanReply.lForemanTotal,
            LForemanDeletion = lForemanReply.lForemanDeletion,
            LForemanHold = lForemanReply.lForemanHold,
            LForemanBlockage = lForemanReply.lForemanBlockage,
            LForemanDetailPresence = lForemanReply.lForemanDetailPresence != 0,
            LForemanDetail = lForemanDetail.LProseValue
        };
    }

    [UnmanagedCallersOnly]
    private static void LForemanStatusAccept(nint lForemanContext, LForemanStatusView* lForemanStatus)
    {
        GCHandle<LConductBox<LForemanOverview>>.FromIntPtr(lForemanContext).Target.lConductValue = new LForemanOverview
        {
            LForemanPresence = lForemanStatus->lForemanPresence != 0,
            LForemanStation = LIdentityEntrance.LIdentityRead(lForemanStatus->lForemanStation),
            LForemanTabPresence = lForemanStatus->lForemanTabPresence != 0,
            LForemanStations = lForemanStatus->lForemanStations,
            LForemanAvailability = lForemanStatus->lForemanAvailability != 0,
            LForemanTotal = lForemanStatus->lForemanTotal,
            LForemanCompletion = lForemanStatus->lForemanCompletion,
            LForemanBacklog = lForemanStatus->lForemanBacklog,
            LForemanRunning = lForemanStatus->lForemanRunning != 0,
            LForemanRespite = lForemanStatus->lForemanRespite != 0,
            LForemanSuspension = lForemanStatus->lForemanSuspension != 0,
            LForemanAutomation = lForemanStatus->lForemanAutomation != 0,
            LForemanRemoval = lForemanStatus->lForemanRemoval != 0,
            LForemanNamePresence = lForemanStatus->lForemanNamePresence != 0,
            LForemanName = LProseEntrance.LProseRead(
                lForemanStatus->lForemanNameBytes,
                lForemanStatus->lForemanNameLength),
            LForemanOrdinalPresence = lForemanStatus->lForemanOrdinalPresence != 0,
            LForemanOrdinal = lForemanStatus->lForemanOrdinal,
            LForemanCaution = lForemanStatus->lForemanCaution,
            LForemanFault = LForemanFaultRead(in lForemanStatus->lForemanFault),
            LForemanSnapshots = LForemanJobsRead(
                lForemanStatus->lForemanSnapshotItems,
                lForemanStatus->lForemanSnapshotCount)
        };
    }

    private static LForemanRefusal LForemanRefusalRead(in LForemanRefusalView lForemanView) =>
        new()
        {
            LForemanKind = lForemanView.lForemanKind,
            LForemanDetailPresence = lForemanView.lForemanDetailPresence != 0,
            LForemanDetail = LProseEntrance.LProseRead(
                lForemanView.lForemanDetailBytes,
                lForemanView.lForemanDetailLength)
        };

    private static LForemanExit? LForemanExitRead(in LForemanExitItem lForemanItem) =>
        lForemanItem.lForemanExitPresence != 0
            ? new(
                lForemanItem.lForemanExitCode,
                LProseEntrance.LProseRead(lForemanItem.lForemanExitKey),
                lForemanItem.lForemanSymbolPresence != 0
                    ? LProseEntrance.LProseRead(lForemanItem.lForemanExitSymbol)
                    : null,
                lForemanItem.lForemanExitVisibility != 0)
            : null;

    private static LForemanFault LForemanFaultRead(in LForemanFaultView lForemanView) =>
        new()
        {
            LForemanPresence = lForemanView.lForemanPresence != 0,
            LForemanCauseKind = lForemanView.lForemanCauseKind,
            LForemanCauseRefusal = LForemanRefusalRead(in lForemanView.lForemanCauseRefusal),
            LForemanExit = LForemanExitRead(in lForemanView.lForemanExit)
        };

    private static LForemanSnapshot LForemanSnapshotRead(LForemanSnapshotView* lForemanItem) =>
        new()
        {
            LForemanOutput = LProseEntrance.LProseRead(
                lForemanItem->lForemanOutputBytes,
                lForemanItem->lForemanOutputLength),
            LForemanStage = lForemanItem->lForemanStage,
            LForemanFraction = lForemanItem->lForemanFraction,
            LForemanMessage = LProseEntrance.LProseRead(
                lForemanItem->lForemanMessageBytes,
                lForemanItem->lForemanMessageLength)
        };

    private static LForemanSnapshot[] LForemanJobsRead(
        LForemanSnapshotView* lForemanItems,
        nuint lForemanCount)
    {
        int lForemanLength = int.CreateChecked(lForemanCount);
        LForemanSnapshot[] lForemanResult = new LForemanSnapshot[lForemanLength];
        foreach (ref LForemanSnapshot lForemanSnapshot in lForemanResult.AsSpan())
        {
            lForemanSnapshot = LForemanSnapshotRead(lForemanItems++);
        }
        return lForemanResult;
    }
}

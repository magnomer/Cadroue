#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LSalveEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, byte, ulong, byte, char*, nuint, byte,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LSalveVerdict> LSalveEditEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, byte, ulong, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LSalveVerdict> LSalveGateEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, byte, ulong, nint,
        delegate* unmanaged<nint, LSalveReadView*, void>, void> LSalveReadEntry;

    private LSalveEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LSalveEditEntry = (delegate* unmanaged<void*, byte*, byte, ulong, byte, char*, nuint, byte,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LSalveVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "salve_edit_commit");
        LSalveGateEntry = (delegate* unmanaged<void*, byte*, byte, byte, ulong, nint, delegate* unmanaged<nint,
            byte*,
            nuint, void>, LSalveVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "salve_gate_run");
        LSalveReadEntry = (delegate* unmanaged<void*, byte*, char*, nuint, byte, ulong, nint,
            delegate* unmanaged<nint,
            LSalveReadView*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "salve_read");
    }

    public static LSalveEntrance LSalveEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LSalveRunOrder = 0;
    private const byte LSalveCancelOrder = 1;
    private const byte LSalveChangeOrder = 0;
    private const byte LSalvePersistOrder = 1;
    private const byte LSalveEnableOrder = 2;
    private const byte LSalveRetainOrder = 3;
    private const byte LSalveFormatOrder = 4;
    private const byte LSalveSetOrder = 5;

    private delegate LSalveVerdict LSalveEditAction(
        void* lConductSession,
        byte* lIdentityBytes,
        nint lSalveContext);

    public LSalveReadReply LSalveEntranceRead(
        Guid lSalveTab, string lSalveStage, bool lSalveOpeningFlag, ulong lSalveOpening)
    {
        LConductBox<LSalveReadReply> lSalveSlot = new();
        using GCHandle<LConductBox<LSalveReadReply>> lSalvePin = new(lSalveSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lSalveTab, lIdentityBytes =>
            {
                fixed (char* lSalveBuffer = lSalveStage)
                {
                    LSalveReadEntry(
                        lConductSession, lIdentityBytes, lSalveBuffer, nuint.CreateChecked(lSalveStage.Length),
                        Unsafe.BitCast<bool, byte>(lSalveOpeningFlag), lSalveOpening,
                        GCHandle<LConductBox<LSalveReadReply>>.ToIntPtr(lSalvePin), &LSalveReadAccept);
                }
            }));
        return lSalveSlot.lConductValue;
    }

    public LSalveReply LSalveEntranceRun(Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening) =>
        LSalveGateRun(lSalveTab, LSalveRunOrder, lSalveOpeningFlag, lSalveOpening);

    public LSalveReply LSalveEntranceCancel(Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening) =>
        LSalveGateRun(lSalveTab, LSalveCancelOrder, lSalveOpeningFlag, lSalveOpening);

    public LSalveEditReply LSalveEntranceChange(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, string lSalveKind, bool lSalveValue) =>
        LSalveKindRun(lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalveChangeOrder, lSalveKind, lSalveValue);

    public LSalveEditReply LSalveEntrancePersist(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, string lSalveKind, bool lSalveValue) =>
        LSalveKindRun(lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalvePersistOrder, lSalveKind, lSalveValue);

    public LSalveEditReply LSalveEntranceEnable(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, bool lSalveValue) =>
        LSalveValueRun(
            lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalveEnableOrder, Unsafe.BitCast<bool, byte>(lSalveValue));

    public LSalveEditReply LSalveEntranceRetain(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, bool lSalveValue) =>
        LSalveValueRun(
            lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalveRetainOrder, Unsafe.BitCast<bool, byte>(lSalveValue));

    public LSalveEditReply LSalveEntranceFormat(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, LSalveForm lSalveForm) =>
        LSalveValueRun(
            lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalveFormatOrder,
            Unsafe.BitCast<LSalveForm, byte>(lSalveForm));

    public LSalveEditReply LSalveEntranceSet(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, LSalveBasis lSalveBasis) =>
        LSalveValueRun(
            lSalveTab, lSalveOpeningFlag, lSalveOpening, LSalveSetOrder,
            Unsafe.BitCast<LSalveBasis, byte>(lSalveBasis));

    private LSalveReply LSalveGateRun(
        Guid lSalveTab, byte lSalveAction, bool lSalveOpeningFlag, ulong lSalveOpening)
    {
        LProseSlot lProseSlot = new();
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        LSalveVerdict lSalveVerdict = lConductEntrance.LConductTabRun(lSalveTab, (lConductSession, lIdentityBytes) =>
            LSalveGateEntry(
                lConductSession, lIdentityBytes, lSalveAction,
                Unsafe.BitCast<bool, byte>(lSalveOpeningFlag), lSalveOpening,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LSalveReply(lSalveVerdict, lProseSlot.LProseValue);
    }

    private LSalveEditReply LSalveKindRun(
        Guid lSalveTab,
        bool lSalveOpeningFlag,
        ulong lSalveOpening,
        byte lSalveOrder,
        string lSalveKind,
        bool lSalveValue) =>
        LSalveEditRun(lSalveTab, (lConductSession, lIdentityBytes, lSalveContext) =>
        {
            fixed (char* lSalveBuffer = lSalveKind)
            {
                return LSalveEditEntry(
                    lConductSession, lIdentityBytes, Unsafe.BitCast<bool, byte>(lSalveOpeningFlag), lSalveOpening,
                    lSalveOrder, lSalveBuffer, nuint.CreateChecked(lSalveKind.Length),
                    Unsafe.BitCast<bool, byte>(lSalveValue),
                    lSalveContext, &LProseEntrance.LProseAccept);
            }
        });

    private LSalveEditReply LSalveValueRun(
        Guid lSalveTab, bool lSalveOpeningFlag, ulong lSalveOpening, byte lSalveOrder, byte lSalveValue) =>
        LSalveEditRun(lSalveTab, (lConductSession, lIdentityBytes, lSalveContext) =>
            LSalveEditEntry(
                lConductSession, lIdentityBytes, Unsafe.BitCast<bool, byte>(lSalveOpeningFlag), lSalveOpening,
                lSalveOrder, null, 0, lSalveValue,
                lSalveContext, &LProseEntrance.LProseAccept));

    private LSalveEditReply LSalveEditRun(Guid lSalveTab, LSalveEditAction lSalveAction)
    {
        LProseSlot lProseSlot = new();
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        LSalveVerdict lSalveVerdict = lConductEntrance.LConductTabRun(lSalveTab, (lConductSession, lIdentityBytes) =>
            lSalveAction(lConductSession, lIdentityBytes, GCHandle<LProseSlot>.ToIntPtr(lProsePin)));
        return new LSalveEditReply(lSalveVerdict, lProseSlot.LProseValue);
    }

    [UnmanagedCallersOnly]
    private static void LSalveReadAccept(nint lSalveContext, LSalveReadView* lSalveView)
    {
        LSalveReadView lSalveReading = *lSalveView;
        LSalveKind[] lSalveDefects = new ReadOnlySpan<LSalveKind>(
            lSalveReading.lSalveDefects, int.CreateChecked(lSalveReading.lSalveDefectCount)).ToArray();
        string lSalveDetail = LProseEntrance.LProseRead(
            lSalveReading.lSalveDetailBytes, lSalveReading.lSalveDetailLength);
        GCHandle<LConductBox<LSalveReadReply>>.FromIntPtr(lSalveContext).Target.lConductValue = new LSalveReadReply(
            lSalveReading.lSalveReplyKind,
            lSalveReading.lSalveStanding,
            lSalveReading.lSalveStageRepair != 0,
            lSalveReading.lSalveStagePersistence != 0,
            lSalveReading.lSalveStagePresence != 0,
            lSalveReading.lSalveSalvageActivation != 0,
            lSalveReading.lSalveSalvagePersistence != 0,
            lSalveReading.lSalveSalvageForm,
            lSalveReading.lSalveSalvageBasis,
            lSalveReading.lSalveSalvageAvailability != 0,
            lSalveReading.lSalveGuard != 0,
            lSalveReading.lSalveScanning != 0,
            lSalveReading.lSalveResultKind,
            lSalveReading.lSalveDefectKind,
            lSalveReading.lSalveDefectPrefix != 0,
            lSalveReading.lSalveFraction,
            lSalveDefects,
            lSalveDetail);
    }
}

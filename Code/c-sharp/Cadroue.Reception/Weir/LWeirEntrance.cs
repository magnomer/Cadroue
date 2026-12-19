#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LWeirEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LWeirViewItem*, void>,
        LWeirVerdict> LWeirReadEntry;
    private readonly delegate* unmanaged<void*, byte*, LWeirForm, LIdentityBlock*, LWeirVerdict> LWeirAddEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LWeirVerdict> LWeirRemoveEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, byte*, nuint*, LWeirVerdict> LWeirSelectEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, nuint, nuint*, LWeirVerdict> LWeirMoveEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LWeirKind, char*, nuint, nuint*, LWeirVerdict>
        LWeirUpdateEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LWeirKind, byte, nuint*, LWeirVerdict> LWeirChangeEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LWeirKind, LWeirJoin, nuint*, LWeirVerdict>
        LWeirAttachEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, char*, nuint, nuint*, LWeirVerdict> LWeirParseEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, byte, nuint*, LWeirVerdict> LWeirMatchEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, byte, byte*, nuint*, LWeirVerdict> LWeirSendEntry;
    private readonly delegate* unmanaged<void*, byte*, LWeirGesture, LWeirRunItem*, LWeirVerdict> LWeirRunEntry;

    private LWeirEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LWeirReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LWeirViewItem*, void>,
            LWeirVerdict>)NativeLibrary.GetExport(lConductLibrary, "weir_read");
        LWeirAddEntry = (delegate* unmanaged<void*, byte*, LWeirForm, LIdentityBlock*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_add");
        LWeirRemoveEntry = (delegate* unmanaged<void*, byte*, byte*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_remove");
        LWeirSelectEntry = (delegate* unmanaged<void*, byte*, byte, byte*, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_select");
        LWeirMoveEntry = (delegate* unmanaged<void*, byte*, byte*, nuint, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_move");
        LWeirUpdateEntry = (delegate* unmanaged<void*, byte*, byte*, LWeirKind, char*, nuint, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_update");
        LWeirChangeEntry = (delegate* unmanaged<void*, byte*, byte*, LWeirKind, byte, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_change");
        LWeirAttachEntry = (delegate* unmanaged<void*, byte*, byte*, LWeirKind, LWeirJoin, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_attach");
        LWeirParseEntry = (delegate* unmanaged<void*, byte*, byte*, char*, nuint, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_parse");
        LWeirMatchEntry = (delegate* unmanaged<void*, byte*, byte*, byte, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_match");
        LWeirSendEntry = (delegate* unmanaged<void*, byte*, byte*, byte, byte*, nuint*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_send");
        LWeirRunEntry = (delegate* unmanaged<void*, byte*, LWeirGesture, LWeirRunItem*, LWeirVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "weir_run");
    }

    public static LWeirEntrance LWeirEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private sealed class LWeirViewSlot
    {
        public bool LWeirSelectionPresence { get; set; }
        public Guid LWeirSelectionId { get; set; }
        public LWeirRule[] LWeirRuleList { get; set; } = [];
        public LWeirTarget[] LWeirTargetList { get; set; } = [];
    }

    public LWeirView LWeirEntranceRead(Guid lWeirTab)
    {
        LWeirViewSlot lWeirSlot = new();
        using GCHandle<LWeirViewSlot> lWeirHolder = new(lWeirSlot);
        LWeirVerdict lWeirVerdict = lConductEntrance.LConductTabRun(lWeirTab,
            (lConductSession, lWeirTabBytes) => LWeirReadEntry(
                lConductSession, lWeirTabBytes,
                GCHandle<LWeirViewSlot>.ToIntPtr(lWeirHolder), &LWeirViewAccept));
        return new LWeirView(
            lWeirVerdict,
            lWeirSlot.LWeirSelectionPresence,
            lWeirSlot.LWeirSelectionId,
            lWeirSlot.LWeirRuleList,
            lWeirSlot.LWeirTargetList);
    }

    public LWeirVerdict LWeirEntranceAdd(Guid lWeirTab, LWeirForm lWeirForm, out Guid lWeirRuleId)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
        {
            LIdentityBlock lWeirOutput = default;
            LWeirVerdict lWeirVerdict = LWeirAddEntry(lConductSession, lWeirTabBytes, lWeirForm, &lWeirOutput);
            return (lWeirVerdict, lWeirOutput);
        });
        lWeirRuleId = LIdentityEntrance.LIdentityRead(lWeirReply.lWeirOutput);
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceRemove(Guid lWeirTab, Guid lWeirRuleId) =>
        lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
                LWeirRemoveEntry(lConductSession, lWeirTabBytes, lWeirRuleBytes)));

    public LWeirVerdict LWeirEntranceSelect(
        Guid lWeirTab, bool lWeirSelectionPresence, Guid lWeirSelectionId, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirSelectionId, lWeirRuleBytes =>
            {
                nuint lWeirOutput = 0;
                LWeirVerdict lWeirVerdict = LWeirSelectEntry(
                    lConductSession, lWeirTabBytes,
                    Unsafe.BitCast<bool, byte>(lWeirSelectionPresence), lWeirRuleBytes, &lWeirOutput);
                return (lWeirVerdict, lWeirOutput);
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceMove(
        Guid lWeirTab, Guid lWeirRuleId, nuint lWeirIndex, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                nuint lWeirOutput = 0;
                LWeirVerdict lWeirVerdict = LWeirMoveEntry(
                    lConductSession, lWeirTabBytes, lWeirRuleBytes, lWeirIndex, &lWeirOutput);
                return (lWeirVerdict, lWeirOutput);
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceUpdate(
        Guid lWeirTab, Guid lWeirRuleId, LWeirKind lWeirKind, string lWeirValue, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                fixed (char* lWeirValueUnit = lWeirValue)
                {
                    nuint lWeirOutput = 0;
                    LWeirVerdict lWeirVerdict = LWeirUpdateEntry(
                        lConductSession, lWeirTabBytes, lWeirRuleBytes, lWeirKind,
                        lWeirValueUnit, nuint.CreateChecked(lWeirValue.Length), &lWeirOutput);
                    return (lWeirVerdict, lWeirOutput);
                }
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceChange(
        Guid lWeirTab, Guid lWeirRuleId, LWeirKind lWeirKind, bool lWeirCase, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                nuint lWeirOutput = 0;
                LWeirVerdict lWeirVerdict = LWeirChangeEntry(
                    lConductSession, lWeirTabBytes, lWeirRuleBytes, lWeirKind,
                    Unsafe.BitCast<bool, byte>(lWeirCase), &lWeirOutput);
                return (lWeirVerdict, lWeirOutput);
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceAttach(
        Guid lWeirTab, Guid lWeirRuleId, LWeirKind lWeirKind, LWeirJoin lWeirJoin, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                nuint lWeirOutput = 0;
                LWeirVerdict lWeirVerdict = LWeirAttachEntry(
                    lConductSession, lWeirTabBytes, lWeirRuleBytes, lWeirKind, lWeirJoin, &lWeirOutput);
                return (lWeirVerdict, lWeirOutput);
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceParse(
        Guid lWeirTab, Guid lWeirRuleId, string lWeirPattern, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                fixed (char* lWeirPatternUnit = lWeirPattern)
                {
                    nuint lWeirOutput = 0;
                    LWeirVerdict lWeirVerdict = LWeirParseEntry(
                        lConductSession, lWeirTabBytes, lWeirRuleBytes,
                        lWeirPatternUnit, nuint.CreateChecked(lWeirPattern.Length), &lWeirOutput);
                    return (lWeirVerdict, lWeirOutput);
                }
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceMatch(
        Guid lWeirTab, Guid lWeirRuleId, bool lWeirWholeState, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
            {
                nuint lWeirOutput = 0;
                LWeirVerdict lWeirVerdict = LWeirMatchEntry(
                    lConductSession, lWeirTabBytes, lWeirRuleBytes,
                    Unsafe.BitCast<bool, byte>(lWeirWholeState), &lWeirOutput);
                return (lWeirVerdict, lWeirOutput);
            }));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirVerdict LWeirEntranceSend(
        Guid lWeirTab, Guid lWeirRuleId, bool lWeirTargetPresence, Guid lWeirTargetTab, out nuint lWeirCount)
    {
        var lWeirReply = lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
            LIdentityEntrance.LIdentityRun(lWeirRuleId, lWeirRuleBytes =>
                LIdentityEntrance.LIdentityRun(lWeirTargetTab, lWeirTargetBytes =>
                {
                    nuint lWeirOutput = 0;
                    LWeirVerdict lWeirVerdict = LWeirSendEntry(
                        lConductSession, lWeirTabBytes, lWeirRuleBytes,
                        Unsafe.BitCast<bool, byte>(lWeirTargetPresence), lWeirTargetBytes, &lWeirOutput);
                    return (lWeirVerdict, lWeirOutput);
                })));
        lWeirCount = lWeirReply.lWeirOutput;
        return lWeirReply.lWeirVerdict;
    }

    public LWeirRunSummary LWeirEntranceRun(Guid lWeirTab, LWeirGesture lWeirGesture) =>
        lConductEntrance.LConductTabRun(lWeirTab, (lConductSession, lWeirTabBytes) =>
        {
            LWeirRunItem lWeirOutput = default;
            LWeirVerdict lWeirVerdict = LWeirRunEntry(lConductSession, lWeirTabBytes, lWeirGesture, &lWeirOutput);
            return new LWeirRunSummary(
                lWeirVerdict,
                lWeirOutput.lWeirRunCount,
                lWeirOutput.lWeirRunTotal,
                lWeirOutput.lWeirRunRemainder,
                lWeirOutput.lWeirRunFault,
                lWeirOutput.lWeirRunCycle);
        });

    [UnmanagedCallersOnly]
    private static void LWeirViewAccept(nint lWeirContext, LWeirViewItem* lWeirView)
    {
        LWeirViewSlot lWeirSlot = GCHandle<LWeirViewSlot>.FromIntPtr(lWeirContext).Target;
        lWeirSlot.LWeirSelectionPresence = lWeirView->lWeirSelectionPresence != 0;
        lWeirSlot.LWeirSelectionId = LIdentityEntrance.LIdentityRead(lWeirView->lWeirSelectionId);
        lWeirSlot.LWeirRuleList = LProseEntrance.LProseArrayRead<LWeirRuleItem, LWeirRule>(
            lWeirView->lWeirRulePointer, lWeirView->lWeirRuleCount, &LWeirRuleRead);
        lWeirSlot.LWeirTargetList = LProseEntrance.LProseArrayRead<LWeirTargetItem, LWeirTarget>(
            lWeirView->lWeirTargetPointer, lWeirView->lWeirTargetCount, &LWeirTargetRead);
    }

    private static LWeirClause LWeirClauseRead(LWeirClauseItem lWeirClause) =>
        new(LProseEntrance.LProseRead(lWeirClause.lWeirValueByte, lWeirClause.lWeirValueLength),
            lWeirClause.lWeirClauseCase != 0,
            lWeirClause.lWeirClauseJoin);

    private static LWeirRule LWeirRuleRead(LWeirRuleItem lWeirRule) =>
        new(LIdentityEntrance.LIdentityRead(lWeirRule.lWeirRuleId),
            lWeirRule.lWeirTargetPresence != 0,
            LIdentityEntrance.LIdentityRead(lWeirRule.lWeirTargetTab),
            lWeirRule.lWeirRuleForm,
            LWeirClauseRead(lWeirRule.lWeirInclusion),
            LWeirClauseRead(lWeirRule.lWeirPrefix),
            LWeirClauseRead(lWeirRule.lWeirEnd),
            LWeirClauseRead(lWeirRule.lWeirExtension),
            LProseEntrance.LProseRead(lWeirRule.lWeirPatternByte, lWeirRule.lWeirPatternLength),
            lWeirRule.lWeirWholeState != 0);

    private static LWeirTarget LWeirTargetRead(LWeirTargetItem lWeirTarget) =>
        new(LIdentityEntrance.LIdentityRead(lWeirTarget.lWeirTargetId),
            lWeirTarget.lWeirTargetKind,
            lWeirTarget.lWeirOrdinalPresence != 0,
            lWeirTarget.lWeirOrdinal,
            lWeirTarget.lWeirNamePresence != 0,
            LProseEntrance.LProseRead(lWeirTarget.lWeirNameByte, lWeirTarget.lWeirNameLength));
}

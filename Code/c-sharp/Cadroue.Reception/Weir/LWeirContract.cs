#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LWeirVerdict : byte
{
    LWeirAcceptance = 1,
    LWeirReasonAbsence = 2,
    LWeirReasonUnsuitability = 3,
    LWeirUnknownReason = 4,
    LWeirReasonMismatch = 5,
    LWeirReasonJoin = 6,
    LWeirReasonDuplicate = 7,
    LWeirUnreachableReason = 8,
    LWeirReasonBoundary = 9
}

public enum LWeirForm : byte
{
    LWeirFormFilename = 0,
    LWeirFormPattern = 1,
    LWeirFormRemainder = 2
}

public enum LWeirKind : byte
{
    LWeirKindInclusion = 0,
    LWeirKindPrefix = 1,
    LWeirKindEnd = 2,
    LWeirKindExtension = 3
}

public enum LWeirJoin : byte
{
    LWeirJoinAbsence = 0,
    LWeirJoinConjunction = 1,
    LWeirJoinDisjunction = 2
}

public enum LWeirGesture : byte
{
    LWeirGestureList = 0,
    LWeirGestureExecution = 1,
    LWeirGestureTotality = 2
}

public readonly record struct LWeirClause(
    string LWeirValue,
    bool LWeirCase,
    LWeirJoin LWeirJoin);

public readonly record struct LWeirRule(
    Guid LWeirRuleId,
    bool LWeirTargetPresence,
    Guid LWeirTargetTab,
    LWeirForm LWeirForm,
    LWeirClause LWeirInclusion,
    LWeirClause LWeirPrefix,
    LWeirClause LWeirEnd,
    LWeirClause LWeirExtension,
    string LWeirPattern,
    bool LWeirWholeState);

public readonly record struct LWeirTarget(
    Guid LWeirTargetId,
    LQuireKind LWeirTargetKind,
    bool LWeirOrdinalPresence,
    uint LWeirOrdinal,
    bool LWeirNamePresence,
    string LWeirName);

public readonly record struct LWeirView(
    LWeirVerdict LWeirVerdict,
    bool LWeirSelectionPresence,
    Guid LWeirSelectionId,
    LWeirRule[] LWeirRuleList,
    LWeirTarget[] LWeirTargetList);

public readonly record struct LWeirRunSummary(
    LWeirVerdict LWeirVerdict,
    nuint LWeirCount,
    nuint LWeirTotal,
    nuint LWeirRemainder,
    nuint LWeirFault,
    nuint LWeirCycle);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWeirClauseItem
{
    public byte* lWeirValueByte;
    public nuint lWeirValueLength;
    public byte lWeirClauseCase;
    public LWeirJoin lWeirClauseJoin;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWeirRuleItem
{
    public LIdentityBlock lWeirRuleId;
    public byte lWeirTargetPresence;
    public LIdentityBlock lWeirTargetTab;
    public LWeirForm lWeirRuleForm;
    public LWeirClauseItem lWeirInclusion;
    public LWeirClauseItem lWeirPrefix;
    public LWeirClauseItem lWeirEnd;
    public LWeirClauseItem lWeirExtension;
    public byte* lWeirPatternByte;
    public nuint lWeirPatternLength;
    public byte lWeirWholeState;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWeirTargetItem
{
    public LIdentityBlock lWeirTargetId;
    public LQuireKind lWeirTargetKind;
    public byte lWeirOrdinalPresence;
    public uint lWeirOrdinal;
    public byte lWeirNamePresence;
    public byte* lWeirNameByte;
    public nuint lWeirNameLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWeirViewItem
{
    public byte lWeirSelectionPresence;
    public LIdentityBlock lWeirSelectionId;
    public LWeirRuleItem* lWeirRulePointer;
    public nuint lWeirRuleCount;
    public LWeirTargetItem* lWeirTargetPointer;
    public nuint lWeirTargetCount;
}

[StructLayout(LayoutKind.Sequential)]
public struct LWeirRunItem
{
    public nuint lWeirRunCount;
    public nuint lWeirRunTotal;
    public nuint lWeirRunRemainder;
    public nuint lWeirRunFault;
    public nuint lWeirRunCycle;
}

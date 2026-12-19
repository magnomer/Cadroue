#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LConcordanceVerdict : byte
{
    LConcordanceStasis = 0,
    LConcordanceAcceptance = 1,
    LConcordanceRefusalAbsence = 2,
    LConcordanceRefusalReading = 3,
    LConcordanceRefusalWriting = 4,
    LConcordanceRefusalCorruption = 5,
    LConcordanceRefusalInvalid = 6
}

public enum LConcordanceScope : byte
{
    LConcordanceGlobalScope = 0,
    LConcordanceTabScope = 1,
    LConcordancePlaybackScope = 2,
    LConcordanceDivisionScope = 3
}

public enum LConcordanceCommand : byte
{
    LConcordanceGuideAction = 0,
    LConcordanceToggleAction = 1,
    LConcordanceClearanceAction = 2,
    LConcordanceReversalAction = 3,
    LConcordanceRestorationAction = 4,
    LConcordanceReleaseAction = 5,
    LConcordanceEnlargementAction = 6,
    LConcordanceReductionAction = 7,
    LConcordancePreviousAction = 8,
    LConcordanceNearestAction = 9,
    LConcordanceNextAction = 10,
    LConcordanceAdditionAction = 11,
    LConcordanceOriginAction = 12,
    LConcordanceDivisionAction = 13,
    LConcordanceEndAction = 14,
    LConcordanceDeletionAction = 15,
    LConcordanceTitleAction = 16
}

public readonly record struct LConcordanceBinding(
    LConcordanceCommand LConcordanceCommand,
    LConcordanceScope LConcordanceScope,
    string LConcordanceGesture);

public readonly record struct LConcordanceReply(
    LConcordanceVerdict LConcordanceVerdict,
    string LConcordanceDetail);

public readonly record struct LConcordanceListReply(
    LConcordanceVerdict LConcordanceVerdict,
    string LConcordanceDetail,
    bool LConcordancePresence,
    LConcordanceBinding[] LConcordanceList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LConcordanceItem
{
    public LConcordanceCommand lConcordanceAction;
    public LConcordanceScope lConcordanceScope;
    public LProseItem lConcordanceGesture;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LConcordanceBatchItem
{
    public LConcordanceItem* lConcordancePointer;
    public nuint lConcordanceCount;
}

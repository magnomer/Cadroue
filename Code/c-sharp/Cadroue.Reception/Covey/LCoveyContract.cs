#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LCoveyVerdict : byte
{
    LCoveyAcceptance = 1,
    LCoveyStasis = 2,
    LCoveyReasonAbsence = 3,
    LCoveyReasonUnsuitability = 4,
    LCoveyReasonEmptiness = 6,
    LCoveyReasonUnavailability = 10
}

public enum LCoveyMode : byte
{
    LCoveyModeManual = 0,
    LCoveyModeAuto = 1
}

public enum LCoveyMatchMode : byte
{
    LCoveyStrictMode = 0,
    LCoveyLooseMode = 1
}

public enum LCoveyNaming : byte
{
    LCoveyFirstNaming = 0,
    LCoveyNamingBase = 1
}

public sealed record LCoveyGroup(
    Guid LCoveyGroupId,
    string LCoveyGroupName,
    string[] LCoveyGroupPaths);

public sealed record LCoveyBoard(
    LCoveyVerdict LCoveyVerdict,
    LCoveyMode LCoveyBoardMode,
    LCoveyMatchMode LCoveyBoardCriterion,
    LCoveyNaming LCoveyBoardNaming,
    LCoveyGroup[] LCoveyBoardGroups);

public sealed record LCoveyGroupReply(
    LCoveyVerdict LCoveyVerdict,
    LCoveyGroup LCoveyGroupItem);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LCoveyGroupItem
{
    public LIdentityBlock lCoveyGroupId;
    public byte* lCoveyNameBytes;
    public nuint lCoveyNameLength;
    public LProseItem* lCoveyGroupPaths;
    public nuint lCoveyPathCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LCoveyBoardView
{
    public LCoveyMode lCoveyBoardMode;
    public LCoveyMatchMode lCoveyBoardCriterion;
    public LCoveyNaming lCoveyBoardNaming;
    public LCoveyGroupItem* lCoveyBoardGroups;
    public nuint lCoveyGroupCount;
}

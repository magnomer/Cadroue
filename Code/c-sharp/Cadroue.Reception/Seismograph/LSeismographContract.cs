#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LSeismographLane : byte
{
    LSeismographSourceLane = 0,
    LSeismographTreatedLane = 1
}

public enum LSeismographStatus : byte
{
    LSeismographEmptyStatus = 0,
    LSeismographLoadingStatus = 1,
    LSeismographReadyStatus = 2,
    LSeismographAbsentStatus = 3,
    LSeismographUpdatingStatus = 4
}

public enum LSeismographToggleState : byte
{
    LSeismographToggleAbsence = 0,
    LSeismographToggleRest = 1,
    LSeismographToggleActivity = 2
}

public enum LSeismographVerdict : byte
{
    LSeismographAcceptance = 1,
    LSeismographReasonAbsence = 2,
    LSeismographReasonRange = 3
}

public readonly record struct LSeismographReading(
    LSeismographVerdict LSeismographVerdict,
    LSeismographStatus LSeismographStatus,
    ushort[] LSeismographLevelList);

[StructLayout(LayoutKind.Sequential)]
public struct LSeismographReadInput
{
    public LIdentityBlock lSeismographTab;
    public LSeismographLane lSeismographLane;
    public uint lSeismographColumnCount;
    public LHourglassPair lSeismographOrigin;
    public LHourglassPair lSeismographLimit;
}

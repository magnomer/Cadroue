#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LMilestoneDirection : byte
{
    LMilestonePreviousDirection = 0,
    LMilestoneNearestDirection = 1,
    LMilestoneNextDirection = 2
}

public enum LMilestoneVerdict : byte
{
    LMilestoneLandingMoment = 1,
    LMilestoneLandingSuspension = 2,
    LMilestoneLandingAbsence = 3,
    LMilestoneLandingFailure = 4
}

public readonly record struct LMilestoneLanding(
    LMilestoneVerdict LMilestoneVerdict,
    TimeSpan LMilestoneMoment);

public readonly record struct LMilestoneRange(
    TimeSpan LMilestoneOrigin,
    TimeSpan LMilestoneLimit);

public sealed record LMilestoneReading(
    TimeSpan[] LMilestoneAnchors,
    LMilestoneRange[] LMilestoneCoverage);

[StructLayout(LayoutKind.Sequential)]
public struct LMilestoneRangePair
{
    public ulong lMilestoneOriginTail;
    public ulong lMilestoneOriginHead;
    public ulong lMilestoneLimitTail;
    public ulong lMilestoneLimitHead;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LMilestoneReadingSnapshot
{
    public LHourglassPair* lMilestoneAnchors;
    public nuint lMilestoneAnchorsLength;
    public LMilestoneRangePair* lMilestoneCoverage;
    public nuint lMilestoneCoverageLength;
}

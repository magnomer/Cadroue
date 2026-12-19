using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public readonly record struct LFootageReading(string LFootagePath, byte LFootageState, ulong LFootageOpening,
    TimeSpan LFootageDuration);

public enum LFootageStream : byte
{
    LFootageStreamVideo = 0,
    LFootageStreamAudio = 1
}

public enum LFootageVerdict : byte
{
    LFootageAcceptance = 1,
    LFootageReasonEmptiness = 2,
    LFootageReasonExclusion = 3,
    LFootageReasonStasis = 4,
    LFootageRefusalAbsence = 5,
    LFootageRefusalStaleness = 6,
    LFootageRefusalRule = 7
}

public readonly record struct LFootageTrack(
    uint LFootageTrackIndex,
    LFootageStream LFootageTrackStream,
    bool LFootageCodingPresence,
    string LFootageCoding,
    bool LFootageTrackSelection,
    bool LFootageTrackAvailability);

public sealed record LFootageTrackReading(
    LFootageVerdict LFootageVerdict,
    ulong LFootageTrackOpening,
    bool LFootageTrackInheritance,
    LFootageTrack[] LFootageTrackList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFootageTrackItem
{
    public uint lFootageTrackIndex;
    public LFootageStream lFootageTrackStream;
    public byte lFootageCodingPresence;
    public byte lFootageTrackSelection;
    public byte lFootageTrackAvailability;
    public byte* lFootageCodingBytes;
    public nuint lFootageCodingLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFootageTrackView
{
    public LFootageTrackItem* lFootageTrackList;
    public nuint lFootageTrackCount;
    public ulong lFootageTrackOpening;
    public byte lFootageTrackInheritance;
}

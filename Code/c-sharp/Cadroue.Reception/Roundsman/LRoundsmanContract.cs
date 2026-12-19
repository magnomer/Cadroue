#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LRoundsmanVerdict : byte
{
    LRoundsmanAcceptance = 1,
    LRoundsmanReasonExhaustion = 2,
    LRoundsmanReasonWorker = 3,
    LRoundsmanReasonAbsence = 4
}

public enum LRoundsmanGroup : byte
{
    LRoundsmanGroupVideo = 0,
    LRoundsmanGroupAudio = 1
}

public enum LRoundsmanFeature : byte
{
    LRoundsmanBrightness = 0,
    LRoundsmanContrast = 1,
    LRoundsmanGamma = 2,
    LRoundsmanSaturation = 3,
    LRoundsmanExposure = 4,
    LRoundsmanCurve = 5,
    LRoundsmanBalance = 6,
    LRoundsmanBalanceManual = 7,
    LRoundsmanCrop = 8,
    LRoundsmanRotation = 9,
    LRoundsmanFlip = 10,
    LRoundsmanScale = 11,
    LRoundsmanVolume = 12,
    LRoundsmanLoudness = 13,
    LRoundsmanDynamics = 14,
    LRoundsmanEqualizer = 15,
    LRoundsmanHighpass = 16,
    LRoundsmanLowpass = 17,
    LRoundsmanNoise = 18
}

public enum LRoundsmanState : byte
{
    LRoundsmanStateProbe = 0,
    LRoundsmanStateReadiness = 1,
    LRoundsmanStateAbsence = 2
}

public enum LRoundsmanLocationKind : byte
{
    LRoundsmanLocationFolder = 0,
    LRoundsmanLocationSearch = 1
}

public readonly record struct LRoundsmanRow(
    LRoundsmanFeature LRoundsmanFeature,
    LRoundsmanGroup LRoundsmanGroup,
    string[] LRoundsmanFilterList,
    LRoundsmanState LRoundsmanState);

public readonly record struct LRoundsmanReading(
    LRoundsmanVerdict LRoundsmanVerdict,
    bool LRoundsmanPresence,
    bool LRoundsmanRevisionPresence,
    string LRoundsmanRevision,
    LRoundsmanLocationKind LRoundsmanLocationKind,
    string LRoundsmanLocationFolder,
    nuint LRoundsmanShortfall,
    LRoundsmanRow[] LRoundsmanRowList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRoundsmanFilterItem
{
    public byte* lRoundsmanFilterByte;
    public nuint lRoundsmanFilterLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRoundsmanRowItem
{
    public LRoundsmanFeature lRoundsmanFeature;
    public LRoundsmanGroup lRoundsmanGroup;
    public LRoundsmanState lRoundsmanState;
    public LRoundsmanFilterItem* lRoundsmanFilterPointer;
    public nuint lRoundsmanFilterCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRoundsmanReadingItem
{
    public byte lRoundsmanRevisionPresence;
    public byte* lRoundsmanRevisionByte;
    public nuint lRoundsmanRevisionLength;
    public LRoundsmanLocationKind lRoundsmanLocationKind;
    public byte* lRoundsmanLocationByte;
    public nuint lRoundsmanLocationLength;
    public nuint lRoundsmanShortfall;
    public LRoundsmanRowItem* lRoundsmanRowPointer;
    public nuint lRoundsmanRowCount;
}

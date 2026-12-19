#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LBlueprintVerdict : byte
{
    LBlueprintAcceptance = 1,
    LBlueprintReasonEmptiness = 2,
    LBlueprintReasonExtension = 3,
    LBlueprintReasonLocation = 4,
    LBlueprintReasonKey = 5,
    LBlueprintReasonUnavailability = 6,
    LBlueprintReasonTab = 7,
    LBlueprintReasonCatalogue = 8,
    LBlueprintReasonAbsence = 9,
    LBlueprintReasonSelection = 10,
    LBlueprintReasonFixity = 11,
    LBlueprintReasonStaleness = 12,
    LBlueprintReasonContainer = 13,
    LBlueprintReasonSize = 14,
    LBlueprintReasonFramerate = 15,
    LBlueprintReasonSample = 16,
    LBlueprintReasonStorage = 17,
    LBlueprintReasonRunning = 18,
    LBlueprintReasonExhaustion = 19,
    LBlueprintReasonWorker = 20
}

public enum LBlueprintStreamMode : byte
{
    LBlueprintModeCopying = 0,
    LBlueprintModeConversion = 1,
    LBlueprintModeExclusion = 2
}

public readonly record struct LBlueprintVideo(
    LBlueprintStreamMode LBlueprintMode,
    string LBlueprintEncoder,
    string LBlueprintRate,
    string LBlueprintQuality,
    string LBlueprintSpeed,
    bool LBlueprintReactivity,
    bool LBlueprintWidthPresence,
    uint LBlueprintWidth,
    bool LBlueprintHeightPresence,
    uint LBlueprintHeight,
    string LBlueprintFramerate,
    string LBlueprintLayout);

public readonly record struct LBlueprintAudio(
    bool LBlueprintInclusion,
    LBlueprintStreamMode LBlueprintMode,
    string LBlueprintEncoder,
    string LBlueprintRate,
    string LBlueprintQuality,
    string LBlueprintSpeed,
    bool LBlueprintSamplePresence,
    uint LBlueprintSample,
    string LBlueprintChannel);

public sealed record LBlueprintReading(
    string[] LBlueprintContainerList,
    string[] LBlueprintExtensionList,
    string[] LBlueprintVideoList,
    string[] LBlueprintAudioList,
    bool LBlueprintFormatIssue,
    LBlueprintVerdict LBlueprintVerdict,
    bool LBlueprintPresence,
    ulong LBlueprintRevision,
    string LBlueprintContainer,
    string LBlueprintExtension,
    string LBlueprintPattern,
    string LBlueprintCollision,
    string LBlueprintSuffix,
    string LBlueprintLocation,
    string LBlueprintFolder,
    LBlueprintVideo LBlueprintVideo,
    LBlueprintAudio LBlueprintAudio);

public readonly record struct LBlueprintTrialRow(
    string LBlueprintFamily,
    string LBlueprintEncoder,
    bool LBlueprintSuccess,
    string LBlueprintDetail);

public sealed record LBlueprintTrialReading(
    LBlueprintVerdict LBlueprintVerdict,
    bool LBlueprintPresence,
    bool LBlueprintRunning,
    bool LBlueprintFailure,
    bool LBlueprintCancellation,
    bool LBlueprintRevisionPresence,
    ulong LBlueprintRevision,
    LBlueprintTrialRow[] LBlueprintRows);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintVideoSnapshot
{
    public LBlueprintStreamMode lBlueprintMode;
    public byte lBlueprintWidthPresence;
    public byte lBlueprintHeightPresence;
    public byte lBlueprintReactivity;
    public uint lBlueprintWidth;
    public uint lBlueprintHeight;
    public byte* lBlueprintEncoderBytes;
    public nuint lBlueprintEncoderLength;
    public byte* lBlueprintRateBytes;
    public nuint lBlueprintRateLength;
    public byte* lBlueprintQualityBytes;
    public nuint lBlueprintQualityLength;
    public byte* lBlueprintSpeedBytes;
    public nuint lBlueprintSpeedLength;
    public byte* lBlueprintFramerateBytes;
    public nuint lBlueprintFramerateLength;
    public byte* lBlueprintLayoutBytes;
    public nuint lBlueprintLayoutLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintAudioSnapshot
{
    public byte lBlueprintInclusion;
    public LBlueprintStreamMode lBlueprintMode;
    public byte lBlueprintSamplePresence;
    public uint lBlueprintSample;
    public byte* lBlueprintEncoderBytes;
    public nuint lBlueprintEncoderLength;
    public byte* lBlueprintRateBytes;
    public nuint lBlueprintRateLength;
    public byte* lBlueprintQualityBytes;
    public nuint lBlueprintQualityLength;
    public byte* lBlueprintSpeedBytes;
    public nuint lBlueprintSpeedLength;
    public byte* lBlueprintChannelBytes;
    public nuint lBlueprintChannelLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintOptionSnapshot
{
    public byte* lBlueprintOptionBytes;
    public nuint lBlueprintOptionLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintReadingSnapshot
{
    public LBlueprintOptionSnapshot* lBlueprintOptionPointer;
    public nuint lBlueprintContainerCount;
    public nuint lBlueprintExtensionCount;
    public nuint lBlueprintVideoCount;
    public nuint lBlueprintAudioCount;
    public byte lBlueprintFormatIssue;
    public ulong lBlueprintRevision;
    public byte* lBlueprintContainerBytes;
    public nuint lBlueprintContainerLength;
    public byte* lBlueprintExtensionBytes;
    public nuint lBlueprintExtensionLength;
    public byte* lBlueprintPatternBytes;
    public nuint lBlueprintPatternLength;
    public byte* lBlueprintCollisionBytes;
    public nuint lBlueprintCollisionLength;
    public byte* lBlueprintSuffixBytes;
    public nuint lBlueprintSuffixLength;
    public byte* lBlueprintLocationBytes;
    public nuint lBlueprintLocationLength;
    public byte* lBlueprintFolderBytes;
    public nuint lBlueprintFolderLength;
    public LBlueprintVideoSnapshot lBlueprintVideo;
    public LBlueprintAudioSnapshot lBlueprintAudio;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintRowSnapshot
{
    public byte lBlueprintSuccess;
    public byte* lBlueprintFamilyBytes;
    public nuint lBlueprintFamilyLength;
    public byte* lBlueprintEncoderBytes;
    public nuint lBlueprintEncoderLength;
    public byte* lBlueprintDetailBytes;
    public nuint lBlueprintDetailLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LBlueprintTrialSnapshot
{
    public byte lBlueprintRunning;
    public byte lBlueprintFailure;
    public byte lBlueprintCancellation;
    public byte lBlueprintRevisionPresence;
    public ulong lBlueprintRevision;
    public LBlueprintRowSnapshot* lBlueprintRows;
    public nuint lBlueprintRowsLength;
}

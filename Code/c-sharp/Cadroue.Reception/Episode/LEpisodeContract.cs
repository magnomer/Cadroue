#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LEpisodeVerdict : byte
{
    LEpisodeAcceptance = 1,
    LEpisodeTabAbsence = 2,
    LEpisodeReasonRestriction = 6,
    LEpisodeReasonStasis = 7,
    LEpisodeReasonUnavailability = 8,
    LEpisodeReasonAbsence = 9,
    LEpisodeReasonMoment = 10,
    LEpisodeReasonClosure = 11,
    LEpisodeReasonStaleness = 12,
    LEpisodeReasonRejection = 13,
    LEpisodeReasonOrder = 14,
    LEpisodeReasonDuration = 15,
    LEpisodeReasonOverlap = 16,
    LEpisodeReasonCeiling = 17,
    LEpisodeReasonRevision = 18,
    LEpisodeReasonIdentifier = 19
}

public enum LEpisodeShade : byte
{
    LEpisodeShadeVisibility = 0,
    LEpisodeShadeConcealment = 1
}

public enum LEpisodePresence : byte
{
    LEpisodePresenceAbsence = 0,
    LEpisodePresenceExistence = 1
}

public enum LEpisodeSizeKind : byte
{
    LEpisodeSizeAbsence = 0,
    LEpisodeSizeDimensions = 1,
    LEpisodeSizeIncompleteness = 2,
    LEpisodeSizeMultiplicity = 3
}

public readonly record struct LEpisodeEditReply(
    LEpisodeVerdict LEpisodeEditStanding);

public readonly record struct LEpisodeSection(
    ulong LEpisodeIdentity,
    string LEpisodeName,
    string LEpisodePrefix,
    string LEpisodeSuffix,
    LHourglassReading LEpisodeOrigin,
    LHourglassReading LEpisodeEnd,
    uint LEpisodeColor,
    LEpisodeShade LEpisodeShade);

public readonly record struct LEpisodeFacts(
    bool LEpisodeFactsPresence,
    string LEpisodePath,
    LEpisodePresence LEpisodeVideoPresence,
    LEpisodePresence LEpisodeAudioPresence,
    LEpisodeSizeKind LEpisodeSizeKind,
    uint LEpisodeWidth,
    uint LEpisodeHeight,
    bool LEpisodeCodingPresence,
    string LEpisodeCoding,
    bool LEpisodeRatePresence,
    uint LEpisodeRateNumerator,
    uint LEpisodeRateDenominator,
    bool LEpisodeSampleratePresence,
    uint LEpisodeSamplerate,
    bool LEpisodeChannelPresence,
    uint LEpisodeChannel);

public sealed record LEpisodeView(
    LEpisodeVerdict LEpisodeVerdict,
    bool LEpisodeReachPresence,
    LHourglassReading LEpisodeReach,
    LEpisodeFacts LEpisodeFacts,
    bool LEpisodeAnchorPresence,
    ulong LEpisodeAnchor,
    bool LEpisodeUndoAvailability,
    bool LEpisodeRedoAvailability,
    LEpisodeSection[] LEpisodeSections,
    ulong[] LEpisodeSelection);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LEpisodeNameInput
{
    public char* lEpisodeNameUnit;
    public nuint lEpisodeNameLength;
    public char* lEpisodePrefixUnit;
    public nuint lEpisodePrefixLength;
    public char* lEpisodeSuffixUnit;
    public nuint lEpisodeSuffixLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LEpisodeEditInput
{
    public byte lEpisodeEditKind;
    public ulong lEpisodeFirstWord;
    public ulong lEpisodeSecondWord;
    public ulong* lEpisodeOrderPointer;
    public nuint lEpisodeOrderCount;
    public ulong* lEpisodeSelectionPointer;
    public nuint lEpisodeSelectionCount;
    public LEpisodeNameInput* lEpisodeNameInput;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LEpisodeSectionSnapshot
{
    public ulong lEpisodeIdentity;
    public byte* lEpisodeNameBytes;
    public nuint lEpisodeNameLength;
    public byte* lEpisodePrefixBytes;
    public nuint lEpisodePrefixLength;
    public byte* lEpisodeSuffixBytes;
    public nuint lEpisodeSuffixLength;
    public ulong lEpisodeOriginTail;
    public ulong lEpisodeOriginHead;
    public ulong lEpisodeEndTail;
    public ulong lEpisodeEndHead;
    public uint lEpisodeColor;
    public LEpisodeShade lEpisodeShade;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LEpisodeSnapshot
{
    public LEpisodeVerdict lEpisodeVerdict;
    public byte lEpisodeReachPresence;
    public ulong lEpisodeReachTail;
    public ulong lEpisodeReachHead;
    public byte lEpisodeFactsPresence;
    public byte* lEpisodePathBytes;
    public nuint lEpisodePathLength;
    public LEpisodePresence lEpisodeVideoPresence;
    public LEpisodePresence lEpisodeAudioPresence;
    public LEpisodeSizeKind lEpisodeSizeKind;
    public uint lEpisodeWidth;
    public uint lEpisodeHeight;
    public byte lEpisodeCodingPresence;
    public byte* lEpisodeCodingBytes;
    public nuint lEpisodeCodingLength;
    public byte lEpisodeRatePresence;
    public uint lEpisodeRateNumerator;
    public uint lEpisodeRateDenominator;
    public byte lEpisodeSampleratePresence;
    public uint lEpisodeSamplerate;
    public byte lEpisodeChannelPresence;
    public uint lEpisodeChannel;
    public byte lEpisodeAnchorPresence;
    public ulong lEpisodeAnchor;
    public byte lEpisodeUndoAvailability;
    public byte lEpisodeRedoAvailability;
    public LEpisodeSectionSnapshot* lEpisodeSections;
    public nuint lEpisodeSectionsLength;
    public ulong* lEpisodeSelection;
    public nuint lEpisodeSelectionLength;
}

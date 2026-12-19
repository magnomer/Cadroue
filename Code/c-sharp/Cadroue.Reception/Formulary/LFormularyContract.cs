#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LFormularyVerdict : byte
{
    LFormularyAcceptance = 1,
    LFormularyReasonAbsence = 2,
    LFormularyReasonFixity = 3,
    LFormularyReasonSelection = 4,
    LFormularyReasonEmptiness = 5,
    LFormularyReasonStasis = 6,
    LFormularyReasonCollision = 7,
    LFormularyReasonOrigin = 8,
    LFormularyReasonOrder = 11,
    LFormularyRefusalPort = 12,
    LFormularyRefusalMalformation = 13,
    LFormularyRefusalBlockage = 14,
    LFormularyRefusalName = 15,
    LFormularyRefusalEmptiness = 16,
    LFormularyRefusalCollision = 17,
    LFormularyRefusalAbsence = 18
}

public enum LFormularyOrigin : byte
{
    LFormularyNativeOrigin = 0,
    LFormularyOriginUser = 1
}

public enum LFormularyAbility : byte
{
    LFormularyAbilityDeletion = 0,
    LFormularyAbilityNaming = 1,
    LFormularyAbilityPlacement = 2,
    LFormularyAbilityAcceptance = 3,
    LFormularyAbilityReversion = 4
}

public readonly record struct LFormularyReply(
    LFormularyVerdict LFormularyVerdict,
    string LFormularyDetail);

public readonly record struct LFormularySummary(
    string LFormularyContainer,
    string LFormularyVideo,
    string LFormularyAudio,
    string LFormularyOutput);

public sealed record LFormularyPreset(
    ulong LFormularyIdentifier,
    string LFormularyName,
    string LFormularyLabel,
    LFormularyOrigin LFormularyOrigin,
    bool LFormularyModification,
    bool LFormularySupport,
    LFormularyAbility[] LFormularyAbilities,
    bool LFormularyHindrancePresence);

public sealed record LFormularyGroup(
    bool LFormularyNamePresence,
    string LFormularyName,
    LFormularyOrigin LFormularyOrigin,
    LFormularyPreset[] LFormularyPresets);

public sealed record LFormularyView(
    LFormularyVerdict LFormularyVerdict,
    string LFormularyDetail,
    ulong LFormularyIdentifier,
    string LFormularySelection,
    LFormularySummary LFormularySummary,
    bool LFormularyBlockage,
    LFormularyGroup[] LFormularyGroups);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFormularyInput
{
    public byte lFormularyKind;
    public byte lFormularyGesture;
    public int lFormularyDirection;
    public byte* lFormularyTab;
    public ulong lFormularyTarget;
    public nuint lFormularyPosition;
    public char* lFormularyPayload;
    public nuint lFormularyPayloadLength;
    public ulong* lFormularyEligibility;
    public nuint lFormularyEligibilityLength;
    public ulong* lFormularyOrder;
    public nuint lFormularyOrderLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFormularyPresetSnapshot
{
    public ulong lFormularyIdentifier;
    public byte* lFormularyNameBytes;
    public nuint lFormularyNameLength;
    public byte* lFormularyLabelBytes;
    public nuint lFormularyLabelLength;
    public LFormularyOrigin lFormularyOrigin;
    public byte lFormularyModification;
    public byte lFormularySupport;
    public byte lFormularyHindrancePresence;
    public LFormularyAbility* lFormularyAbilities;
    public nuint lFormularyAbilitiesLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFormularyGroupSnapshot
{
    public byte lFormularyNamePresence;
    public LFormularyOrigin lFormularyOrigin;
    public byte* lFormularyNameBytes;
    public nuint lFormularyNameLength;
    public LFormularyPresetSnapshot* lFormularyPresets;
    public nuint lFormularyPresetsLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LFormularySnapshot
{
    public LFormularyVerdict lFormularyVerdict;
    public byte lFormularyBlockage;
    public ulong lFormularyIdentifier;
    public byte* lFormularyDetailBytes;
    public nuint lFormularyDetailLength;
    public byte* lFormularySelectionBytes;
    public nuint lFormularySelectionLength;
    public byte* lFormularyContainerBytes;
    public nuint lFormularyContainerLength;
    public byte* lFormularyVideoBytes;
    public nuint lFormularyVideoLength;
    public byte* lFormularyAudioBytes;
    public nuint lFormularyAudioLength;
    public byte* lFormularyOutputBytes;
    public nuint lFormularyOutputLength;
    public LFormularyGroupSnapshot* lFormularyGroups;
    public nuint lFormularyGroupsLength;
}

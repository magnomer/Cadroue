#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LWatchmanVerdict : byte
{
    LWatchmanAcceptance = 1,
    LWatchmanRejection = 2,
    LWatchmanFailure = 3
}

public readonly record struct LWatchmanReply(
    LWatchmanVerdict LWatchmanVerdict,
    string LWatchmanDetail);

public readonly record struct LWatchmanField(
    string LWatchmanName,
    double LWatchmanValue,
    double LWatchmanMinimum,
    double LWatchmanMaximum);

public sealed record LWatchmanView(
    bool LWatchmanPresence,
    bool LWatchmanFractionPresence,
    double LWatchmanFraction,
    bool LWatchmanPersistence,
    bool LWatchmanReadiness,
    bool LWatchmanRestriction,
    bool LWatchmanActivation,
    int LWatchmanMode,
    string LWatchmanProfile,
    bool LWatchmanColorPresence,
    double LWatchmanHue,
    double LWatchmanSaturation,
    double LWatchmanBrightness,
    LWatchmanField[] LWatchmanFields,
    string[] LWatchmanProfiles);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWatchmanInput
{
    public byte lWatchmanKind;
    public byte lWatchmanFlag;
    public byte* lWatchmanTab;
    public char* lWatchmanStage;
    public nuint lWatchmanStageLength;
    public char* lWatchmanSlot;
    public nuint lWatchmanSlotLength;
    public char* lWatchmanPayload;
    public nuint lWatchmanPayloadLength;
    public double lWatchmanHue;
    public double lWatchmanSaturation;
    public double lWatchmanBrightness;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWatchmanFieldSnapshot
{
    public byte* lWatchmanNameBytes;
    public nuint lWatchmanNameLength;
    public double lWatchmanValue;
    public double lWatchmanMinimum;
    public double lWatchmanMaximum;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWatchmanProfileSnapshot
{
    public byte* lWatchmanProfileBytes;
    public nuint lWatchmanProfileLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LWatchmanSnapshot
{
    public byte lWatchmanPresence;
    public byte lWatchmanFractionPresence;
    public byte lWatchmanPersistence;
    public byte lWatchmanReadiness;
    public byte lWatchmanRestriction;
    public byte lWatchmanActivation;
    public byte lWatchmanColorPresence;
    public int lWatchmanMode;
    public double lWatchmanFraction;
    public double lWatchmanHue;
    public double lWatchmanSaturation;
    public double lWatchmanBrightness;
    public byte* lWatchmanProfileBytes;
    public nuint lWatchmanProfileLength;
    public LWatchmanFieldSnapshot* lWatchmanFields;
    public nuint lWatchmanFieldsLength;
    public LWatchmanProfileSnapshot* lWatchmanProfiles;
    public nuint lWatchmanProfilesLength;
}

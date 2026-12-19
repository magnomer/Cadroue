#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LHeadcountOffer : byte
{
    LHeadcountOfferAbsence,
    LHeadcountOfferRenewal,
    LHeadcountOfferCancellation,
    LHeadcountOfferRelay,
}

public enum LHeadcountVerdict : byte
{
    LHeadcountAcceptance = 1,
    LHeadcountReasonAbsence = 2,
    LHeadcountReasonUnavailability = 3
}

public enum LHeadcountKind : byte
{
    LHeadcountKindDivision = 0,
    LHeadcountKindEdit = 1,
    LHeadcountKindFix = 2,
    LHeadcountKindAudio = 3,
    LHeadcountKindConversion = 4,
    LHeadcountKindCombination = 5
}

public enum LHeadcountCondition : byte
{
    LHeadcountPendingCondition = 0,
    LHeadcountConditionRunning = 1,
    LHeadcountConditionCompletion = 2,
    LHeadcountConditionFailure = 3,
    LHeadcountUnresolvedCondition = 4,
    LHeadcountPartialCondition = 5,
    LHeadcountConditionBlockage = 6,
    LHeadcountConditionCancellation = 7
}

public enum LHeadcountKeeper : byte
{
    LHeadcountKeeperAbsence = 0,
    LHeadcountKeeperStation = 1,
    LHeadcountKeeperSibling = 2,
    LHeadcountKeeperStranger = 3
}

public readonly record struct LHeadcountLine(
    Guid LHeadcountIdentity,
    LHeadcountKind LHeadcountKind,
    string LHeadcountTab,
    bool LHeadcountNamePresence, string LHeadcountName,
    bool LHeadcountMeasurement, bool LHeadcountUrgency,
    LHourglassReading LHeadcountLength,
    double LHeadcountFraction,
    LHeadcountCondition LHeadcountCondition, LHeadcountKeeper LHeadcountKeeper,
    bool LHeadcountRatioPresence, double LHeadcountRatio,
    bool LHeadcountStage,
    bool LHeadcountSubject, bool LHeadcountSelection);

public readonly record struct LHeadcountFolio(
    bool LHeadcountNamePresence, string LHeadcountName,
    LHeadcountLine[] LHeadcountLineList);

public readonly record struct LHeadcountSheet(
    Guid LHeadcountBatch,
    bool LHeadcountOpeningPresence, long LHeadcountOpening,
    nuint LHeadcountInputNumber,
    bool LHeadcountCompletion, bool LHeadcountSelection,
    LHeadcountFolio[] LHeadcountGroupList);

public readonly record struct LHeadcountView(
    bool LHeadcountSharing,
    LHeadcountSheet[] LHeadcountSheetList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountLineItem
{
    public LIdentityBlock lHeadcountIdentity;
    public LHeadcountKind lHeadcountKind;
    public byte* lHeadcountTabByte;
    public nuint lHeadcountTabLength;
    public LHeadcountOption<LProseItem> lHeadcountName;
    public byte lHeadcountMeasurement;
    public byte lHeadcountUrgency;
    public ulong lHeadcountLowWord;
    public ulong lHeadcountHighWord;
    public double lHeadcountFraction;
    public LHeadcountCondition lHeadcountCondition;
    public LHeadcountKeeper lHeadcountKeeper;
    public LHeadcountOption<double> lHeadcountRatio;
    public byte lHeadcountStage;
    public byte lHeadcountSubject;
    public byte lHeadcountSelection;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountGroupItem
{
    public LHeadcountOption<LProseItem> lHeadcountName;
    public LHeadcountLineItem* lHeadcountLinePointer;
    public nuint lHeadcountLineCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountSheetItem
{
    public LIdentityBlock lHeadcountBatch;
    public LHeadcountOption<long> lHeadcountOpening;
    public nuint lHeadcountInputNumber;
    public byte lHeadcountCompletion;
    public byte lHeadcountSelection;
    public LHeadcountGroupItem* lHeadcountGroupPointer;
    public nuint lHeadcountGroupCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountViewItem
{
    public byte lHeadcountSharing;
    public LHeadcountSheetItem* lHeadcountSheetPointer;
    public nuint lHeadcountSheetCount;
}

public abstract record LHeadcountDetail;

public enum LHeadcountState : byte
{
    LHeadcountFactAbsence = 0,
    LHeadcountFactValue = 1,
    LHeadcountFactMeasurement = 2,
    LHeadcountFactMedia = 3,
    LHeadcountFactSetting = 4,
    LHeadcountFactSound = 5
}

public readonly record struct LHeadcountReply<Value>(LHeadcountVerdict LHeadcountVerdict, Value LHeadcountValue);

public enum LHeadcountPhase : byte
{
    LHeadcountPhaseAbsence,
    LHeadcountPhaseStartup,
    LHeadcountPhaseEncoding
}

[StructLayout(LayoutKind.Sequential)]
public readonly record struct LHeadcountOption<Value>(byte LHeadcountPresence, Value LHeadcountValue);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountExtraItem
{
    public LProseItem lHeadcountKey;
    public LProseItem lHeadcountValue;
}

public sealed record LHeadcountExtraPair(
    string LHeadcountKey, string LHeadcountValue);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountSideItem
{
    public LHeadcountState lHeadcountSizeState;
    public long lHeadcountSize;
    public int lHeadcountWidth;
    public int lHeadcountHeight;
    public LHeadcountState lHeadcountScaleState;
    public LProseItem lHeadcountScale;
    public double lHeadcountFrequency;
    public LHeadcountState lHeadcountRateState;
    public LProseItem lHeadcountRate;
    public LHeadcountState lHeadcountIntervalState;
    public double lHeadcountKeyframe;
    public LHeadcountState lHeadcountDurationState;
    public long lHeadcountDuration;
    public LHeadcountState lHeadcountLoudnessState;
    public double lHeadcountLoudness;
    public LHeadcountOption<LProseItem> lHeadcountCoding;
    public LHeadcountOption<long> lHeadcountBitrate;
    public LHeadcountOption<int> lHeadcountSamplerate;
    public LHeadcountOption<LProseItem> lHeadcountExtension;
}

public sealed record LHeadcountSide(
    LHeadcountState LHeadcountSizeState, long LHeadcountSize,
    int LHeadcountWidth, int LHeadcountHeight,
    LHeadcountState LHeadcountScaleState,
    string LHeadcountScale,
    double LHeadcountFrequency,
    LHeadcountState LHeadcountRateState,
    string LHeadcountRate,
    LHeadcountState LHeadcountIntervalState, double LHeadcountKeyframe,
    LHeadcountState LHeadcountDurationState, long LHeadcountDuration,
    LHeadcountState LHeadcountLoudnessState, double LHeadcountLoudness,
    LHeadcountOption<string> LHeadcountCoding,
    LHeadcountOption<long> LHeadcountBitrate,
    LHeadcountOption<int> LHeadcountSamplerate,
    LHeadcountOption<string> LHeadcountExtension);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct LHeadcountMeter(
    LHeadcountOption<long> LHeadcountSpan,
    LHeadcountOption<double> LHeadcountSpeed,
    LHeadcountOption<double> LHeadcountRatio);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountEncodingItem
{
    public LProseItem lHeadcountMode;
    public LProseItem lHeadcountStream;
    public byte lHeadcountConversion;
    public LProseItem lHeadcountEncoder;
    public LProseItem lHeadcountControl;
    public LProseItem lHeadcountQuality;
    public LHeadcountOption<LProseItem> lHeadcountSpeed;
    public LProseItem lHeadcountPixel;
    public LHeadcountExtraItem* lHeadcountExtraPointer;
    public nuint lHeadcountExtraCount;
    public LProseItem lHeadcountSamplerate;
    public LProseItem lHeadcountChannels;
}

public sealed record LHeadcountEncoding(
    string LHeadcountMode, string LHeadcountStream,
    bool LHeadcountConversion,
    string LHeadcountEncoder,
    string LHeadcountControl, string LHeadcountQuality,
    LHeadcountOption<string> LHeadcountSpeed,
    string LHeadcountPixel,
    LHeadcountExtraPair[] LHeadcountExtraList, string LHeadcountSamplerate,
    string LHeadcountChannels);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountExitItem
{
    public byte lHeadcountExitPresence;
    public int lHeadcountExitCode;
    public LProseItem lHeadcountExitKey;
    public byte lHeadcountSymbolPresence;
    public LProseItem lHeadcountExitSymbol;
    public byte lHeadcountExitVisibility;
}

public sealed record LHeadcountExit(
    int LHeadcountExitCode,
    string LHeadcountExitKey,
    string? LHeadcountExitSymbol,
    bool LHeadcountExitVisibility);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountJobItem
{
    public LHeadcountSideItem lHeadcountSource;
    public LHeadcountSideItem lHeadcountOutput;
    public byte lHeadcountSound;
    public LHeadcountMeter lHeadcountMeter;
    public LHeadcountCondition lHeadcountCondition;
    public LHeadcountPhase lHeadcountPhase;
    public LHeadcountKeeper lHeadcountKeeper;
    public LProseItem lHeadcountMessage;
    public LHeadcountExitItem lHeadcountExit;
    public LProseItem lHeadcountTab;
    public LProseItem* lHeadcountSourcePointer;
    public nuint lHeadcountSourceCount;
    public LProseItem lHeadcountDestination;
    public long lHeadcountCreation;
    public LHeadcountOption<long> lHeadcountOnset;
    public LHeadcountOption<long> lHeadcountTerminus;
    public int lHeadcountAttemptNumber;
    public byte lHeadcountUrgency;
    public LHeadcountEncodingItem lHeadcountVideo;
    public LHeadcountEncodingItem lHeadcountAudio;
}

public sealed record LHeadcountJob(
    LHeadcountSide LHeadcountSource, LHeadcountSide LHeadcountOutput,
    bool LHeadcountSound,
    LHeadcountMeter LHeadcountMeter,
    LHeadcountCondition LHeadcountCondition, LHeadcountPhase LHeadcountPhase,
    LHeadcountKeeper LHeadcountKeeper,
    string LHeadcountMessage,
    LHeadcountExit? LHeadcountExit,
    string LHeadcountTab,
    string[] LHeadcountSourceList,
    string LHeadcountDestination,
    long LHeadcountCreation,
    LHeadcountOption<long> LHeadcountOnset, LHeadcountOption<long> LHeadcountTerminus,
    int LHeadcountAttemptNumber,
    bool LHeadcountUrgency,
    LHeadcountEncoding LHeadcountVideo, LHeadcountEncoding LHeadcountAudio) : LHeadcountDetail;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LHeadcountBatchItem
{
    public LHeadcountMeter lHeadcountMeter;
    public LHeadcountOption<long> lHeadcountSourceTotal;
    public LHeadcountOption<long> lHeadcountOutputTotal;
    public LProseItem* lHeadcountSourcePointer;
    public nuint lHeadcountSourceCount;
    public LProseItem* lHeadcountOutputPointer;
    public nuint lHeadcountOutputCount;
}

public sealed record LHeadcountBatch(
    LHeadcountMeter LHeadcountMeter,
    LHeadcountOption<long> LHeadcountSourceTotal, LHeadcountOption<long> LHeadcountOutputTotal,
    string[] LHeadcountSourceList, string[] LHeadcountOutputList) : LHeadcountDetail;

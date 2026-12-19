#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LForemanVerdict : byte
{
    LForemanAcceptance = 1,
    LForemanCancelPrompt = 2,
    LForemanDeletePrompt = 3,
    LForemanActivePrompt = 4,
    LForemanClearancePrompt = 5,
    LForemanBatchPrompt = 6,
    LForemanAdvisory = 7,
    LForemanFailureHost = 8,
    LForemanFailureStation = 9,
    LForemanRefusalName = 12,
    LForemanRefusalEncoding = 13,
    LForemanRefusalSheet = 14,
    LForemanRefusalConflict = 15,
    LForemanRefusalContention = 16,
    LForemanRefusalOccupancy = 17
}

public enum LForemanOrder : byte
{
    LForemanStartOrder = 0,
    LForemanPauseOrder = 1,
    LForemanStopOrder = 2,
    LForemanCancelOrder = 3,
    LForemanBoardOrder = 4,
    LForemanDoneOrder = 5,
    LForemanSelectionOrder = 6,
    LForemanBatchOrder = 7,
    LForemanSharingOrder = 8,
    LForemanAutoOrder = 9,
    LForemanResetOrder = 10,
    LForemanRecallOrder = 11
}

public enum LForemanStage : byte
{
    LForemanStageAbsence = 0,
    LForemanStageEncoding = 1,
    LForemanStageExtract = 2,
    LForemanStageAnalysis = 3,
    LForemanStageTreatment = 4,
    LForemanStageMultiplex = 5,
    LForemanStageDuplicate = 6,
    LForemanStageVerification = 7,
    LForemanStageRepair = 8,
    LForemanStagePass = 9
}

public enum LForemanCaution : byte
{
    LForemanCautionAbsence = 0,
    LForemanCautionRespite = 1
}

public enum LForemanRefusalKind : byte
{
    LForemanRefusalAbsence = 0,
    LForemanRefusalName = 3,
    LForemanRefusalEncoding = 4,
    LForemanRefusalSheet = 5,
    LForemanRefusalConflict = 6,
    LForemanRefusalContention = 7,
    LForemanRefusalOccupancy = 8
}

public enum LForemanCauseKind : byte
{
    LForemanCauseAbsence = 0,
    LForemanPreviewCause = 3,
    LForemanSettlementCause = 5,
    LForemanExecutionCause = 6,
    LForemanCleanupCause = 7
}

[StructLayout(LayoutKind.Sequential)]
public struct LForemanGateInput
{
    public ulong lForemanStamp;
    public LIdentityBlock lForemanTarget;
    public LIdentityBlock lForemanItem;
    public LForemanOrder lForemanOrder;
    public byte lForemanFlag;
}

[StructLayout(LayoutKind.Sequential)]
public struct LForemanGateReply
{
    public ulong lForemanStamp;
    public nuint lForemanCount;
    public nuint lForemanTotal;
    public nuint lForemanDeletion;
    public nuint lForemanHold;
    public nuint lForemanBlockage;
    public byte lForemanDetailPresence;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LForemanRefusalView
{
    public byte* lForemanDetailBytes;
    public nuint lForemanDetailLength;
    public LForemanRefusalKind lForemanKind;
    public byte lForemanDetailPresence;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LForemanExitItem
{
    public byte lForemanExitPresence;
    public int lForemanExitCode;
    public LProseItem lForemanExitKey;
    public byte lForemanSymbolPresence;
    public LProseItem lForemanExitSymbol;
    public byte lForemanExitVisibility;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LForemanFaultView
{
    public LForemanRefusalView lForemanCauseRefusal;
    public LForemanExitItem lForemanExit;
    public byte lForemanPresence;
    public LForemanCauseKind lForemanCauseKind;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LForemanSnapshotView
{
    public byte* lForemanOutputBytes;
    public nuint lForemanOutputLength;
    public double lForemanFraction;
    public byte* lForemanMessageBytes;
    public nuint lForemanMessageLength;
    public LForemanStage lForemanStage;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LForemanStatusView
{
    public nuint lForemanStations;
    public nuint lForemanTotal;
    public nuint lForemanCompletion;
    public nuint lForemanBacklog;
    public byte* lForemanNameBytes;
    public nuint lForemanNameLength;
    public LForemanSnapshotView* lForemanSnapshotItems;
    public nuint lForemanSnapshotCount;
    public LForemanFaultView lForemanFault;
    public uint lForemanOrdinal;
    public LIdentityBlock lForemanStation;
    public byte lForemanPresence;
    public byte lForemanTabPresence;
    public byte lForemanRunning;
    public byte lForemanRespite;
    public byte lForemanSuspension;
    public byte lForemanAutomation;
    public byte lForemanRemoval;
    public byte lForemanNamePresence;
    public byte lForemanOrdinalPresence;
    public LForemanCaution lForemanCaution;
    public byte lForemanAvailability;
}

public sealed record LForemanGateAnswer
{
    public LForemanVerdict LForemanVerdict { get; init; }
    public ulong LForemanStamp { get; init; }
    public nuint LForemanCount { get; init; }
    public nuint LForemanTotal { get; init; }
    public nuint LForemanDeletion { get; init; }
    public nuint LForemanHold { get; init; }
    public nuint LForemanBlockage { get; init; }
    public bool LForemanDetailPresence { get; init; }
    public string LForemanDetail { get; init; } = string.Empty;
}

public sealed record LForemanRefusal
{
    public LForemanRefusalKind LForemanKind { get; init; }
    public bool LForemanDetailPresence { get; init; }
    public string LForemanDetail { get; init; } = string.Empty;
}

public sealed record LForemanExit(
    int LForemanExitCode,
    string LForemanExitKey,
    string? LForemanExitSymbol,
    bool LForemanExitVisibility);

public sealed record LForemanFault
{
    public bool LForemanPresence { get; init; }
    public LForemanCauseKind LForemanCauseKind { get; init; }
    public LForemanRefusal LForemanCauseRefusal { get; init; } = new();
    public LForemanExit? LForemanExit { get; init; }
}

public sealed record LForemanSnapshot
{
    public string LForemanOutput { get; init; } = string.Empty;
    public LForemanStage LForemanStage { get; init; }
    public double LForemanFraction { get; init; }
    public string LForemanMessage { get; init; } = string.Empty;
}

public sealed record LForemanOverview
{
    public bool LForemanPresence { get; init; }
    public Guid LForemanStation { get; init; }
    public bool LForemanTabPresence { get; init; }
    public nuint LForemanStations { get; init; }
    public nuint LForemanTotal { get; init; }
    public nuint LForemanCompletion { get; init; }
    public nuint LForemanBacklog { get; init; }
    public bool LForemanRunning { get; init; }
    public bool LForemanRespite { get; init; }
    public bool LForemanSuspension { get; init; }
    public bool LForemanAutomation { get; init; }
    public bool LForemanRemoval { get; init; }
    public bool LForemanNamePresence { get; init; }
    public string LForemanName { get; init; } = string.Empty;
    public bool LForemanOrdinalPresence { get; init; }
    public uint LForemanOrdinal { get; init; }
    public bool LForemanAvailability { get; init; }
    public LForemanCaution LForemanCaution { get; init; }
    public LForemanFault LForemanFault { get; init; } = new();
    public LForemanSnapshot[] LForemanSnapshots { get; init; } = [];
}

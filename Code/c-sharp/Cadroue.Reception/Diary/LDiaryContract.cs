#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LDiaryKind : byte
{
    LDiaryKindInfo = 0,
    LDiaryKindLoading = 1,
    LDiaryKindCaution = 2,
    LDiaryKindFault = 3,
    LDiaryKindInteraction = 4,
    LDiaryKindWork = 5,
    LDiaryKindUi = 6,
    LDiaryKindMedia = 7
}

public enum LDiaryVerdict : byte
{
    LDiaryAcceptance = 1,
    LDiaryReasonPath = 2,
    LDiaryReasonReading = 3,
    LDiaryReasonWriting = 4,
    LDiaryReasonSetting = 5
}

public readonly record struct LDiaryExit(
    int LDiaryExitCode,
    string LDiaryExitKey,
    string? LDiaryExitSymbol,
    bool LDiaryExitVisibility);

public readonly record struct LDiaryRow(
    ulong LDiaryRowSequence,
    ulong LDiaryRowTime,
    LDiaryKind LDiaryRowKind,
    string LDiaryRowSummary,
    string? LDiaryRowDetail,
    double? LDiaryRowSpan,
    LDiaryExit? LDiaryRowExit);

public readonly record struct LDiaryFile(
    string LDiaryFileName,
    string LDiaryFilePath);

public readonly record struct LDiaryFilesReply(
    LDiaryVerdict LDiaryVerdict,
    LDiaryFile[] LDiaryFileList,
    string LDiaryDetail);

public readonly record struct LDiaryContentReply(
    LDiaryVerdict LDiaryVerdict,
    string LDiaryContent,
    string LDiaryDetail);

public readonly record struct LDiaryVerbosityReply(
    LDiaryVerdict LDiaryVerdict,
    string LDiaryDetail);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDiaryExitItem
{
    public byte lDiaryExitPresence;
    public int lDiaryExitCode;
    public LProseItem lDiaryExitKey;
    public byte lDiarySymbolPresence;
    public LProseItem lDiaryExitSymbol;
    public byte lDiaryExitVisibility;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDiaryRowItem
{
    public ulong lDiaryRowSequence;
    public ulong lDiaryRowTime;
    public LDiaryKind lDiaryRowKind;
    public LProseItem lDiaryRowSummary;
    public byte lDiaryDetailFlag;
    public LProseItem lDiaryRowDetail;
    public byte lDiarySpanFlag;
    public double lDiaryRowSpan;
    public LDiaryExitItem lDiaryRowExit;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDiaryBatchItem
{
    public LDiaryRowItem* lDiaryRowPointer;
    public nuint lDiaryRowCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDiaryFileItem
{
    public LProseItem lDiaryFileName;
    public LProseItem lDiaryFilePath;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDiaryFilesItem
{
    public LDiaryFileItem* lDiaryFilePointer;
    public nuint lDiaryFileCount;
}

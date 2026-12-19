#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LDioramaVerdict : byte
{
    LDioramaAcceptance = 1,
    LDioramaAbsence = 2,
    LDioramaNameRefusal = 4,
    LDioramaSourceRefusal = 5,
    LDioramaInvalidity = 6,
    LDioramaReadRefusal = 7,
    LDioramaWriteRefusal = 8,
    LDioramaDrain = 10
}

public readonly record struct LDioramaReply(
    LDioramaVerdict LDioramaVerdict,
    string LDioramaDetail);

public readonly record struct LDioramaView(
    string[] LDioramaEntries,
    string LDioramaSelection,
    bool LDioramaAlteration);

public readonly record struct LDioramaTicket(nint LDioramaPointer);

public readonly record struct LDioramaPrepareReply(
    LDioramaVerdict LDioramaVerdict,
    LDioramaTicket LDioramaTicket,
    string LDioramaDetail);

public readonly record struct LDioramaLayout(
    Guid LDioramaIdentity,
    double[] LDioramaPanelWidth,
    bool LDioramaExportHiding,
    nuint[] LDioramaPanelFold);

public readonly record struct LDioramaRestoreReply(
    bool LDioramaAcceptance,
    bool LDioramaReasonPresence,
    string LDioramaReason,
    LDioramaLayout[] LDioramaLayoutList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDioramaViewItem
{
    public LProseItem* lDioramaEntryPointer;
    public nuint lDioramaEntryCount;
    public LProseItem lDioramaActiveName;
    public byte lDioramaDirtyFlag;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDioramaLayoutItem
{
    public LIdentityBlock lDioramaIdentity;
    public double* lDioramaWidthPointer;
    public nuint lDioramaWidthCount;
    public nuint* lDioramaFoldPointer;
    public nuint lDioramaFoldCount;
    public byte lDioramaExportHiding;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LDioramaRestoreItem
{
    public LDioramaLayoutItem* lDioramaLayoutPointer;
    public nuint lDioramaLayoutCount;
    public byte lDioramaRestoreAcceptance;
    public byte lDioramaRestorePresence;
    public LProseItem lDioramaRestoreReason;
}

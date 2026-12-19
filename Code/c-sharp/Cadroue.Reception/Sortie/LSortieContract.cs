#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LSortieTargetKind : byte
{
    LSortieTargetAbsence = 0,
    LSortieTargetEnding = 1,
    LSortieTargetTab = 2
}

public enum LSortieVerdict : byte
{
    LSortieAcceptance = 1,
    LSortieReasonAbsence = 2,
    LSortieReasonIncompatibility = 4,
    LSortieReasonIdentifier = 9,
    LSortieReasonCycle = 11
}

public readonly record struct LSortieOption(
    LSortieTargetKind LSortieTargetKind,
    Guid LSortieTargetTab,
    bool LSortieKindPresence,
    LQuireKind LSortieKind,
    bool LSortieOrdinalPresence,
    uint LSortieOrdinal,
    bool LSortieNamePresence,
    string LSortieName);

public readonly record struct LSortieFace(
    LSortieVerdict LSortieVerdict,
    LSortieTargetKind LSortieTargetKind,
    Guid LSortieTargetTab,
    bool LSortieAutomation,
    bool LSortieVisibility,
    bool LSortieAutoVisibility,
    LSortieOption[] LSortieOptionList);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSortieOptionItem
{
    public LSortieTargetKind lSortieTargetKind;
    public LIdentityBlock lSortieTargetTab;
    public byte lSortieKindPresence;
    public LQuireKind lSortieKind;
    public byte lSortieOrdinalPresence;
    public uint lSortieOrdinal;
    public byte lSortieNamePresence;
    public byte* lSortieNameByte;
    public nuint lSortieNameLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSortieFaceItem
{
    public LSortieTargetKind lSortieTargetKind;
    public LIdentityBlock lSortieTargetTab;
    public byte lSortieAutomation;
    public byte lSortieVisibility;
    public byte lSortieAutoVisibility;
    public LSortieOptionItem* lSortieOptionPointer;
    public nuint lSortieOptionCount;
}

public readonly record struct LSortiePreview(string LSortiePicture, string LSortieSound);

[StructLayout(LayoutKind.Sequential)]
public struct LSortiePreviewItem
{
    public LProseItem lSortiePicture;
    public LProseItem lSortieSound;
}

public enum LSortieGesture : byte
{
    LSortieQueuedGesture,
    LSortieUrgentGesture,
    LSortieTotalityGesture
}

public enum LSortieResult : byte
{
    LSortieAcceptance,
    LSortieRefusalIdentifier,
    LSortieRefusalSource,
    LSortieRefusalVacancy,
    LSortieRefusalAbsence,
    LSortieRefusalIncompatibility,
    LSortieRefusalDestination,
    LSortieRefusalEmptiness,
    LSortieRefusalRestriction,
    LSortieRefusalUnavailability,
    LSortieStartOverlap,
    LSortieStartSpawn,
    LSortieStartExhaustion
}

public enum LSortieReceiptKind : byte
{
    LSortieReceiptDiscovery,
    LSortieReceiptOperation,
    LSortieReceiptSupersession,
    LSortieReceiptSummary,
    LSortieReceiptPage
}

public enum LSortieEnding : byte
{
    LSortieEndingCompletion,
    LSortieEndingHalt,
    LSortieEndingFailure
}

public enum LSortieRowStatus : byte
{
    LSortieRowAcceptance,
    LSortieRowSkip,
    LSortieRowRefusal,
    LSortieRowUncertainty
}

public enum LSortieSkip : byte
{
    LSortieSkipSeal,
    LSortieSkipAbsence,
    LSortieSkipSibling
}

public readonly record struct LSortieAdmission(
    LSortieResult LSortieResult, ulong LSortieSerial);

public readonly record struct LSortieRow(
    nuint LSortieOrdinal, string LSortiePath, string LSortieGroup, nuint LSortieJobs,
    LSortieRowStatus LSortieStatus, LSortieSkip LSortieSkip, LSortieResult LSortieReason);

public sealed record LSortieReceipt(
    LSortieReceiptKind LSortieKind, ulong LSortieSerial, Guid LSortieTab,
    ulong LSortiePendingSerial, Guid LSortiePendingTab,
    nuint LSortieJobs, nuint LSortieOmission, nuint LSortieRefusal,
    nuint LSortieUncertainty, nuint LSortieTotal, LSortieEnding LSortieEnding,
    LSortieGesture LSortieGesture,
    LSortieResult LSortieReason,
    bool LSortiePathPresence, string LSortiePath, ulong LSortiePageCount,
    LSortieRow[] LSortieRowList);

[StructLayout(LayoutKind.Sequential)]
public struct LSortieAdmissionItem
{
    public ulong lSortieSerial;
}

[StructLayout(LayoutKind.Sequential)]
public struct LSortieRowItem
{
    public nuint lSortieOrdinal;
    public LProseItem lSortiePath;
    public LProseItem lSortieGroup;
    public nuint lSortieJobs;
    public LSortieRowStatus lSortieStatus;
    public LSortieSkip lSortieSkip;
    public LSortieResult lSortieReason;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSortieReceiptItem
{
    public LSortieReceiptKind lSortieKind;
    public ulong lSortieSerial;
    public LIdentityBlock lSortieTab;
    public ulong lSortiePendingSerial;
    public LIdentityBlock lSortiePendingTab;
    public nuint lSortieJobs;
    public nuint lSortieOmission;
    public nuint lSortieRefusal;
    public nuint lSortieUncertainty;
    public nuint lSortieTotal;
    public LSortieEnding lSortieEnding;
    public LSortieGesture lSortieGesture;
    public LSortieResult lSortieReason;
    public byte lSortiePathPresence;
    public LProseItem lSortiePath;
    public ulong lSortiePageCount;
    public LSortieRowItem* lSortieRowPointer;
    public nuint lSortieRowCount;
}

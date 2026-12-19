#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LQuireKind : byte
{
    LQuireKindDivision = 0,
    LQuireKindEdit = 1,
    LQuireKindFix = 2,
    LQuireKindAudio = 3,
    LQuireKindConversion = 4,
    LQuireKindMerger = 5,
    LQuireKindChannel = 6,
    LQuireKindBatch = 7
}

public enum LQuireVerdict : byte
{
    LQuireAcceptance = 1,
    LQuireConfirmation = 2,
    LQuireStasis = 3,
    LQuireReasonAbsence = 4,
    LQuireReasonUnavailability = 5,
    LQuireReasonKind = 6
}

public readonly record struct LQuireTitle(
    Guid LQuireIdentity,
    LQuireKind LQuireKind,
    bool LQuireNamePresence,
    string LQuireName,
    bool LQuireOrdinalPresence,
    uint LQuireOrdinal,
    bool LQuireSelection);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LQuireTitleItem
{
    public LIdentityBlock lQuireIdentity;
    public LQuireKind lQuireKind;
    public byte lQuireNamePresence;
    public byte* lQuireNameByte;
    public nuint lQuireNameLength;
    public byte lQuireOrdinalPresence;
    public uint lQuireOrdinal;
    public byte lQuireSelection;
}

public readonly record struct LQuireResult(LQuireVerdict LQuireVerdict, Guid LQuireIdentity);

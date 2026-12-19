#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LLadingVerdict : byte
{
    LLadingAcceptance = 1,
    LLadingStasis = 2,
    LLadingReasonAbsence = 3,
    LLadingReasonEmptiness = 4,
    LLadingReasonUnsuitability = 5,
    LLadingReasonUnavailability = 6
}

public readonly record struct LLadingRow(
    ulong LLadingRowNumber,
    string LLadingRowPath,
    bool LLadingRowSeal);

public sealed record LLadingReading(
    LLadingVerdict LLadingVerdict,
    bool LLadingNumberPresence,
    ulong LLadingReadingNumber,
    LLadingRow[] LLadingReadingEntries,
    bool LLadingReadingAddition);

public sealed record LLadingSelection(
    LLadingVerdict LLadingVerdict,
    ulong[] LLadingSelectionNumbers,
    bool LLadingPreviewPresence,
    string LLadingSelectionPreview);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LLadingEntryItem
{
    public ulong lLadingEntryNumber;
    public byte* lLadingPathBytes;
    public nuint lLadingPathLength;
    public byte lLadingEntrySeal;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LLadingReadingView
{
    public byte lLadingNumberPresence;
    public ulong lLadingNumber;
    public LLadingEntryItem* lLadingEntries;
    public nuint lLadingEntryCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LLadingSelectionView
{
    public ulong* lLadingNumbers;
    public nuint lLadingNumberCount;
    public byte lLadingPreviewPresence;
    public byte* lLadingPreviewBytes;
    public nuint lLadingPreviewLength;
}

namespace Cadroue.Deportment;

public sealed record QLadingSelection(
    string? QLadingSelectionCurrent,
    IReadOnlyList<string> QLadingSelectionPath);

public sealed record QLadingCaption(
    string QLadingHeaderLabel = "",
    string QLadingMinimizeTip = "",
    string QLadingMaximizeTip = "",
    string QLadingFileTip = "",
    string QLadingFolderTip = "",
    string QLadingRemoveTip = "",
    string QLadingClearTip = "");

public sealed class QLadingRow
{
    public ulong QLadingRowNumber { get; init; }
    public string QLadingRowPath { get; init; } = string.Empty;
    public string QLadingRowTitle { get; init; } = string.Empty;
    public string QLadingRowTip { get; init; } = string.Empty;
    public bool QLadingRowSeal { get; init; }
    public bool QLadingRowSelection { get; set; }
}

public sealed record QLadingTransfer(string[] QLadingTransferPath);

internal record struct QLadingDragState(
    double? QLadingDragAbscissa,
    double? QLadingDragOrdinate,
    QLadingRow? QLadingDragRow,
    bool QLadingDragHold);

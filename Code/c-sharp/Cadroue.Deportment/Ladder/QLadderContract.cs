using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed record QLadderCaption(
    string QLadderHideTip = "",
    string QLadderShowTip = "",
    string QLadderSortTip = "",
    string QLadderDeleteTip = "",
    string QLadderClearTip = "",
    string QLadderDotTip = "");

public sealed partial class QLadderRow : ObservableObject
{
    public ulong QLadderRowId { get; init; }

    [ObservableProperty] private string _qLadderRowColor = "#FF2C6CCE";
    [ObservableProperty] private string _qLadderRowOrdinal = string.Empty;
    [ObservableProperty] private string _qLadderRowName = string.Empty;
    [ObservableProperty] private bool _qLadderRowTint;
    [ObservableProperty] private string _qLadderRowAffix = string.Empty;
    [ObservableProperty] private string _qLadderRowOrigin = string.Empty;
    [ObservableProperty] private string _qLadderRowEnd = string.Empty;
    [ObservableProperty] private string _qLadderRowSpan = string.Empty;
    [ObservableProperty] private bool _qLadderRowSelection;
    [ObservableProperty] private bool _qLadderRowShade;
    [ObservableProperty] private bool _qLadderRowEditing;
    [ObservableProperty] private string _qLadderDraftName = string.Empty;
    [ObservableProperty] private string _qLadderDraftPrefix = string.Empty;
    [ObservableProperty] private string _qLadderDraftSuffix = string.Empty;
    [ObservableProperty] private int _qLadderRowMarker;
}

internal record struct QLadderDragState(
    double? QLadderDragAbscissa,
    double? QLadderDragOrdinate,
    QLadderRow? QLadderDragRow,
    bool QLadderDragFlag);

internal readonly record struct QLadderSelection(
    ulong[] QLadderSelectionList,
    bool QLadderAnchorPresence,
    ulong QLadderAnchor);

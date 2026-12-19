using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public interface QCoveyFilePort
{
    bool QCoveyFileCheck(Guid lCoveyTab, IReadOnlyList<string> lCoveyPath);
    bool QCoveyFileAdd(Guid lCoveyTab, IReadOnlyList<string> lCoveyPath);
}

public sealed record QCoveyCaption(
    string QCoveyMinimizeTip = "",
    string QCoveyMaximizeTip = "",
    string QCoveyManualLabel = "",
    string QCoveyManualTip = "",
    string QCoveyAutoLabel = "",
    string QCoveyAutoTip = "",
    string QCoveyStrictLabel = "",
    string QCoveyStrictTip = "",
    string QCoveyLooseLabel = "",
    string QCoveyLooseTip = "",
    string QCoveyFirstLabel = "",
    string QCoveyFirstTip = "",
    string QCoveyRemoveLabel = "",
    string QCoveyRemoveTip = "",
    string QCoveySortTip = "",
    string QCoveyRenameTip = "",
    string QCoveyEditorTip = "",
    string QCoveyDeleteTip = "",
    string QCoveyRowTip = "");

public sealed partial class QCoveyCard : ObservableObject
{
    public Guid QCoveyCardId { get; init; }
    public ObservableCollection<QCoveyRow> QCoveyRowList { get; } = [];

    [ObservableProperty] private string _qCoveyCardName = string.Empty;
    [ObservableProperty] private string _qCoveyCardDraft = string.Empty;
    [ObservableProperty] private bool _qCoveyCardEditing;
    [ObservableProperty] private string _qCoveyCardLabel = string.Empty;
    [ObservableProperty] private string _qCoveyCardRemoval = string.Empty;
}

public sealed partial class QCoveyRow : ObservableObject
{
    public Guid QCoveyRowGroup { get; init; }
    public string QCoveyRowPath { get; init; } = string.Empty;
    public string QCoveyRowName { get; init; } = string.Empty;

    [ObservableProperty] private string _qCoveyRowOrdinal = string.Empty;
    [ObservableProperty] private string _qCoveyRowRemoval = string.Empty;
}

public sealed record QCoveyTransfer(Guid QCoveyTransferGroup, string QCoveyTransferPath);

internal record struct QCoveyDragState(
    double? QCoveyDragAbscissa,
    double? QCoveyDragOrdinate,
    QCoveyRow? QCoveyDragRow);

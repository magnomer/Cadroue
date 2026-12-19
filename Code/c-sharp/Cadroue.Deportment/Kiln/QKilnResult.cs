using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment.Kiln;

public sealed partial class QKilnRow : ObservableObject
{
    private readonly string _qKilnRowLabel;
    [ObservableProperty] private bool _qKilnExpandState;
    [ObservableProperty] private string _qKilnToggleLabel;

    public QKilnRow(
        string qKilnRowFamily,
        string qKilnRowEncoder,
        bool qKilnRowSuccess,
        string qKilnRowStatus,
        string qKilnRowDetail,
        bool qKilnDetailState,
        string qKilnRowLabel)
    {
        QKilnRowFamily = qKilnRowFamily;
        QKilnRowEncoder = qKilnRowEncoder;
        QKilnRowSuccess = qKilnRowSuccess;
        QKilnRowStatus = qKilnRowStatus;
        QKilnRowDetail = qKilnRowDetail;
        QKilnDetailState = qKilnDetailState;
        _qKilnRowLabel = qKilnRowLabel;
        _qKilnToggleLabel = QKilnLabelFormat(qKilnRowLabel, false);
        QKilnToggleAction = new RelayCommand(QKilnRowToggle);
    }

    public string QKilnRowFamily { get; }
    public string QKilnRowEncoder { get; }
    public bool QKilnRowSuccess { get; }
    public string QKilnRowStatus { get; }
    public string QKilnRowDetail { get; }
    public bool QKilnDetailState { get; }
    public IRelayCommand QKilnToggleAction { get; }

    private void QKilnRowToggle()
    {
        QKilnExpandState = !QKilnExpandState;
        QKilnToggleLabel = QKilnLabelFormat(_qKilnRowLabel, QKilnExpandState);
    }

    private static string QKilnLabelFormat(string qKilnRowLabel, bool qKilnExpandState) =>
        qKilnRowLabel + (qKilnExpandState ? "  ▴" : "  ▾");
}

public sealed partial class QKilnResult : ObservableObject
{
    [ObservableProperty] private string _qKilnTitle = string.Empty;
    [ObservableProperty] private string _qKilnCloseLabel = string.Empty;
    [ObservableProperty] private string _qKilnFamilyHeader = string.Empty;
    [ObservableProperty] private string _qKilnEncoderHeader = string.Empty;
    [ObservableProperty] private string _qKilnStatusHeader = string.Empty;
    [ObservableProperty] private string _qKilnNoticeMessage = string.Empty;
    [ObservableProperty] private bool _qKilnNoticeState;
    [ObservableProperty] private string _qKilnEmptyMessage = string.Empty;
    [ObservableProperty] private bool _qKilnEmptyState = true;
    [ObservableProperty] private bool _qKilnTableState;

    public QKilnResult(Action qKilnCloseAction) =>
        QKilnCloseAction = new RelayCommand(qKilnCloseAction);

    public ObservableCollection<QKilnRow> QKilnRowList { get; } = [];
    public IRelayCommand QKilnCloseAction { get; }
    internal byte? QKilnResultStream { get; set; }

    internal void QKilnResultUpdate(
        string qKilnTitle,
        string qKilnCloseLabel,
        string qKilnFamilyHeader,
        string qKilnEncoderHeader,
        string qKilnStatusHeader,
        string qKilnNoticeMessage,
        string qKilnEmptyMessage,
        IReadOnlyList<QKilnRow> qKilnRows)
    {
        QKilnTitle = qKilnTitle;
        QKilnCloseLabel = qKilnCloseLabel;
        QKilnFamilyHeader = qKilnFamilyHeader;
        QKilnEncoderHeader = qKilnEncoderHeader;
        QKilnStatusHeader = qKilnStatusHeader;
        QKilnNoticeMessage = qKilnNoticeMessage;
        QKilnNoticeState = qKilnNoticeMessage.Length > 0;
        QKilnRowList.Clear();
        foreach (QKilnRow qKilnRow in qKilnRows) { QKilnRowList.Add(qKilnRow); }
        QKilnTableState = qKilnRows.Count > 0;
        QKilnEmptyState = qKilnRows.Count == 0;
        QKilnEmptyMessage = qKilnRows.Count == 0 ? qKilnEmptyMessage : string.Empty;
    }
}

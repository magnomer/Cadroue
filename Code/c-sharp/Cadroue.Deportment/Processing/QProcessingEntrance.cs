using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QProcessingEntrance : ObservableObject
{
    private readonly LRegimenEntrance _lProcessingRegimen;
    private readonly LItineraryEntrance _lProcessingItinerary;
    private readonly LWatchmanEntrance _lProcessingWatchman;
    private readonly Func<string, string> _qProcessingPhrase;
    private readonly QMissiveEntrance _qProcessingMissive;
    private Guid _qProcessingTab;
    private LQuireKind? _qProcessingKind;
    private string _qProcessingStage = string.Empty;
    private string[] _qProcessingFileList = [];
    private bool _qProcessingOpenFlag;

    [ObservableProperty] private string _qProcessingTitle = string.Empty;
    [ObservableProperty] private string _qProcessingSkipLabel = string.Empty;
    [ObservableProperty] private string _qProcessingSkipTip = string.Empty;
    [ObservableProperty] private string _qProcessingHideCaption = string.Empty;
    [ObservableProperty] private string _qProcessingShowCaption = string.Empty;
    [ObservableProperty] private string _qProcessingUpCaption = string.Empty;
    [ObservableProperty] private string _qProcessingDownCaption = string.Empty;
    [ObservableProperty] private string _qProcessingMonitorCaption = string.Empty;
    [ObservableProperty] private bool _qProcessingCollapseState = true;
    [ObservableProperty] private bool _qProcessingAudioState;
    [ObservableProperty] private bool _qProcessingSkipPresence;
    [ObservableProperty] private bool _qProcessingSkipState;
    [ObservableProperty] private bool _qProcessingSkipAccess = true;
    [ObservableProperty] private bool _qProcessingListShade;

    public event Action<bool>? QProcessingCollapseAlteration;
    public event Action<Guid, LQuireKind, string, string[]>? QProcessingStageAlteration;
    internal event Action<Guid>? QProcessingPreviewAlteration;
    public event Action? QProcessingMonitorAlteration;

    private QProcessingEntrance(
        LRegimenEntrance lProcessingRegimen, LItineraryEntrance lProcessingItinerary,
        LWatchmanEntrance lProcessingWatchman, Func<string, string> qProcessingPhrase,
        QMissiveEntrance qProcessingMissive)
    {
        _qProcessingMissive = qProcessingMissive;
        (_lProcessingRegimen, _lProcessingItinerary, _lProcessingWatchman, _qProcessingPhrase) =
            (lProcessingRegimen, lProcessingItinerary, lProcessingWatchman, qProcessingPhrase);
        QProcessingHideAction = new RelayCommand(() => QProcessingCollapseSet(true));
        QProcessingShowAction = new RelayCommand(() => QProcessingCollapseSet(false));
        QProcessingUpAction = new RelayCommand(() => QProcessingOrderMove(-1));
        QProcessingDownAction = new RelayCommand(() => QProcessingOrderMove(1));
        QProcessingMonitorAction = new RelayCommand(() => QProcessingMonitorAlteration?.Invoke());
        QProcessingSkipAction = new RelayCommand(QProcessingSkipToggle);
        QProcessingStageAction = new RelayCommand<string>(QProcessingStageSelect);
    }

    public ObservableCollection<QProcessingRow> QProcessingRowList { get; } = [];
    public IRelayCommand QProcessingHideAction { get; }
    public IRelayCommand QProcessingShowAction { get; }
    public IRelayCommand QProcessingUpAction { get; }
    public IRelayCommand QProcessingDownAction { get; }
    public IRelayCommand QProcessingMonitorAction { get; }
    public IRelayCommand QProcessingSkipAction { get; }
    public IRelayCommand<string> QProcessingStageAction { get; }

    public static QProcessingEntrance QProcessingEntranceCreate(
        LRegimenEntrance lProcessingRegimen, LItineraryEntrance lProcessingItinerary,
        LWatchmanEntrance lProcessingWatchman, Func<string, string> qProcessingPhrase,
        QMissiveEntrance qProcessingMissive) =>
        new(lProcessingRegimen, lProcessingItinerary, lProcessingWatchman, qProcessingPhrase, qProcessingMissive);

    public void QProcessingEntranceOpen()
    {
        if (_qProcessingOpenFlag) { return; }
        _qProcessingOpenFlag = true;
        QProcessingTitle = _qProcessingPhrase("Processing.Header.Title");
        QProcessingSkipLabel = _qProcessingPhrase("Processing.Skip.Label");
        QProcessingSkipTip = _qProcessingPhrase("Processing.Skip.Tooltip");
        QProcessingHideCaption = _qProcessingPhrase("Processing.Hide.Tooltip");
        QProcessingShowCaption = _qProcessingPhrase("Processing.Show.Tooltip");
        QProcessingUpCaption = _qProcessingPhrase("Processing.MoveUp.Tooltip");
        QProcessingDownCaption = _qProcessingPhrase("Processing.MoveDown.Tooltip");
        QProcessingMonitorCaption = _qProcessingPhrase("NormalizePreview.Button.Tooltip");
    }

    internal void QProcessingFileSet(Guid qProcessingTab, string[] qProcessingFileList) =>
        _qProcessingFileList = qProcessingTab == _qProcessingTab ? qProcessingFileList : [];

    internal void QProcessingSelectionApply(
        LQuireTitle qProcessingTitle, string[] qProcessingFileList, LRegimenView? qProcessingSheet,
        (Guid, string, LWatchmanView) qProcessingDetector)
    {
        if (!_qProcessingOpenFlag) { return; }
        Guid qProcessingTab = qProcessingTitle.LQuireSelection ? qProcessingTitle.LQuireIdentity : Guid.Empty;
        LQuireKind? qProcessingKind = qProcessingTitle.LQuireSelection ? qProcessingTitle.LQuireKind : null;
        bool qProcessingSwitch = qProcessingTab != _qProcessingTab || qProcessingKind != _qProcessingKind;
        (_qProcessingTab, _qProcessingKind, _qProcessingFileList) =
            (qProcessingTab, qProcessingKind, qProcessingFileList);
        if (qProcessingSwitch) { _qProcessingStage = string.Empty; }
        QProcessingEntranceUpdate(qProcessingSheet, qProcessingDetector);
    }

    internal void QProcessingSplitUpdate(Guid qProcessingTab, string qProcessingKey, LWatchmanView qProcessingView) =>
        QProcessingEntranceUpdate(null, (qProcessingTab, qProcessingKey, qProcessingView));

    internal void QProcessingEditUpdate(Guid qProcessingTab, LRegimenView? qProcessingSheet) =>
        QProcessingEntranceUpdate(qProcessingTab == _qProcessingTab ? qProcessingSheet : null);

    internal void QProcessingEntranceUpdate(
        LRegimenView? qProcessingSheet = null, (Guid, string, LWatchmanView)? qProcessingDetector = null)
    {
        if (!_qProcessingOpenFlag) { return; }
        if (_qProcessingTab == Guid.Empty || _qProcessingKind is not
            (LQuireKind.LQuireKindEdit or LQuireKind.LQuireKindAudio or LQuireKind.LQuireKindDivision))
        {
            QProcessingStateReset();
            return;
        }

        bool qProcessingAudio = _qProcessingKind == LQuireKind.LQuireKindAudio;
        bool qProcessingSplitFlag = _qProcessingKind == LQuireKind.LQuireKindDivision;
        QProcessingAudioState = qProcessingAudio;
        QProcessingSkipPresence = !qProcessingSplitFlag;
        if (qProcessingAudio) { QProcessingAudioDraw(); }
        else if (qProcessingSplitFlag) { QProcessingSplitDraw(qProcessingDetector); }
        else { QProcessingEditDraw(qProcessingSheet ?? _lProcessingRegimen.LRegimenEntranceRead(_qProcessingTab)); }
    }

    public void QProcessingCollapseSet(bool qProcessingFlag)
    {
        QProcessingCollapseAlteration?.Invoke(qProcessingFlag);
        QProcessingCollapseState = qProcessingFlag;
    }

    public void QProcessingEntranceClose()
    {
        if (!_qProcessingOpenFlag) { return; }
        _qProcessingOpenFlag = false;
        _qProcessingTab = Guid.Empty;
        _qProcessingKind = null;
        _qProcessingStage = string.Empty;
        _qProcessingFileList = [];
        QProcessingStateReset();
    }

    private void QProcessingStateReset()
    {
        QProcessingAudioState = false;
        QProcessingSkipPresence = false;
        QProcessingSkipState = false;
        QProcessingSkipAccess = true;
        QProcessingListShade = false;
        QProcessingRowList.Clear();
    }

    private void QProcessingEditDraw(LRegimenView qProcessingView)
    {
        QProcessingSkipState = qProcessingView.LRegimenOmission;
        QProcessingSkipAccess = !qProcessingView.LRegimenAccessGuard;
        QProcessingListShade = QProcessingSkipState || qProcessingView.LRegimenAccessGuard;

        List<QProcessingRow> qProcessingItems = [];
        foreach (var (qProcessingKey, qProcessingLabelKey, qProcessingActivity, qProcessingAvailability)
            in QProcessingPart.QProcessingEditRead(qProcessingView))
        {
            qProcessingItems.Add(new QProcessingRow(
                qProcessingKey,
                _qProcessingPhrase(qProcessingLabelKey),
                string.Empty,
                qProcessingKey == _qProcessingStage,
                qProcessingActivity,
                qProcessingAvailability && !qProcessingView.LRegimenAccessGuard));
        }

        QProcessingRowSync(qProcessingItems);
    }

    private void QProcessingAudioDraw()
    {
        LItineraryView qProcessingOrder = _lProcessingItinerary.LItineraryOrderRead(_qProcessingTab);
        string[] qProcessingKeys = qProcessingOrder.LItineraryStanding == 0
            && qProcessingOrder.LItineraryValueList.Length > 0
            ? qProcessingOrder.LItineraryValueList
            : QProcessingPart.QProcessingAudioStages.Select(qProcessingItem => qProcessingItem.Key).ToArray();
        byte qProcessingMask = qProcessingOrder.LItineraryStanding == 0 ? qProcessingOrder.LItineraryFlag : (byte)0;
        bool qProcessingGuard = (qProcessingMask & 0x80) != 0;
        QProcessingSkipState = (qProcessingMask & 0x40) != 0;
        QProcessingSkipAccess = !qProcessingGuard;
        QProcessingListShade = QProcessingSkipState || qProcessingGuard;

        List<QProcessingRow> qProcessingItems = [];
        int qProcessingIndex = 0;
        foreach (string qProcessingKey in qProcessingKeys)
        {
            if (!QProcessingPart.QProcessingAudioTable.TryGetValue(qProcessingKey, out string? qProcessingLabelKey))
            { continue; }
            bool qProcessingActivity = (qProcessingMask & (1 << qProcessingIndex)) != 0;
            ++qProcessingIndex;
            qProcessingItems.Add(new QProcessingRow(
                qProcessingKey,
                _qProcessingPhrase(qProcessingLabelKey),
                qProcessingIndex.ToString(CultureInfo.InvariantCulture),
                qProcessingKey == _qProcessingStage,
                qProcessingActivity,
                !qProcessingGuard));
        }

        QProcessingRowSync(qProcessingItems);
    }

    private void QProcessingSplitDraw((Guid, string, LWatchmanView)? qProcessingDetector)
    {
        QProcessingSkipState = false;
        QProcessingSkipAccess = true;
        QProcessingListShade = false;

        List<QProcessingRow> qProcessingItems = [];
        foreach ((string qProcessingKey, string qProcessingLabelKey) in QProcessingPart.QProcessingSplitStages)
        {
            LWatchmanView qProcessingView = qProcessingDetector is
                (var qProcessingTab, var qProcessingStage, var qProcessingSheet)
                && qProcessingTab == _qProcessingTab && qProcessingStage == qProcessingKey
                ? qProcessingSheet : _lProcessingWatchman.LWatchmanEntranceRead(_qProcessingTab, qProcessingKey);
            qProcessingItems.Add(new QProcessingRow(
                qProcessingKey,
                _qProcessingPhrase(qProcessingLabelKey),
                string.Empty,
                qProcessingKey == _qProcessingStage,
                qProcessingView.LWatchmanPresence && qProcessingView.LWatchmanActivation,
                !qProcessingView.LWatchmanRestriction));
        }

        QProcessingRowSync(qProcessingItems);
    }

    private void QProcessingRowSync(List<QProcessingRow> qProcessingItems)
    {
        int qProcessingIndex = 0;
        foreach (QProcessingRow qProcessingItem in qProcessingItems)
            QProcessingRowSet(qProcessingIndex++, qProcessingItem);
        while (QProcessingRowList.Count > qProcessingIndex)
            QProcessingRowList.RemoveAt(QProcessingRowList.Count - 1);
    }

    private void QProcessingRowSet(int qProcessingIndex, QProcessingRow qProcessingItem)
    {
        if (qProcessingIndex < QProcessingRowList.Count)
        {
            if (QProcessingRowList.ElementAtOrDefault(qProcessingIndex) == qProcessingItem) return;
            QProcessingRowList.RemoveAt(qProcessingIndex);
        }
        QProcessingRowList.Insert(qProcessingIndex, qProcessingItem);
    }

    private void QProcessingStageSelect(string? qProcessingStage)
    {
        if (!_qProcessingOpenFlag || string.IsNullOrEmpty(qProcessingStage)
            || _qProcessingTab == Guid.Empty || _qProcessingKind is not { } qProcessingKind)
            return;
        _qProcessingStage = qProcessingStage;
        QProcessingStageAlteration?.Invoke(_qProcessingTab, qProcessingKind, qProcessingStage, _qProcessingFileList);
        if (qProcessingKind != LQuireKind.LQuireKindDivision)
        {
            QProcessingEntranceUpdate();
            return;
        }
        for (int qProcessingIndex = 0; qProcessingIndex < QProcessingRowList.Count; ++qProcessingIndex)
        {
            QProcessingRow qProcessingRow = QProcessingRowList.ElementAtOrDefault(qProcessingIndex);
            bool qProcessingSelection = qProcessingRow.QProcessingRowKey == _qProcessingStage;
            if (qProcessingRow.QProcessingRowSelection != qProcessingSelection)
                QProcessingRowSet(qProcessingIndex,
                    qProcessingRow with { QProcessingRowSelection = qProcessingSelection });
        }
    }

    private void QProcessingSkipToggle()
    {
        if (!_qProcessingOpenFlag || _qProcessingTab == Guid.Empty || _qProcessingKind is not { } qProcessingKind)
            return;
        bool qProcessingTarget = !QProcessingSkipState;
        if (qProcessingKind == LQuireKind.LQuireKindEdit)
        {
            var qProcessingReply = _lProcessingRegimen.LRegimenSectionEnable(
                _qProcessingTab, _qProcessingFileList, 1, qProcessingTarget);
            var qProcessingVerdict = qProcessingReply.LRegimenVerdict;
            QProcessingPreviewApply(qProcessingVerdict is
                LRegimenVerdict.LRegimenRevision or LRegimenVerdict.LRegimenPropagation);
            if (qProcessingVerdict is LRegimenVerdict.LRegimenRevision or LRegimenVerdict.LRegimenParity) return;
            QProcessingFailureShow(QProcessingSkipLabel, qProcessingVerdict switch
            {
                LRegimenVerdict.LRegimenPropagation => "Processing.Refusal.Propagation",
                LRegimenVerdict.LRegimenFailure => "Processing.Refusal.Save",
                LRegimenVerdict.LRegimenRefusalAccess => "Processing.Refusal.Disablement",
                _ => "Processing.Refusal.Incompatibility",
            }, qProcessingReply.LRegimenDetail);
        }
        else if (qProcessingKind == LQuireKind.LQuireKindAudio)
            QProcessingAudioApply(_lProcessingItinerary.LItineraryStageUpdate(
                _qProcessingTab, "skip", "active", qProcessingTarget ? "true" : "false", _qProcessingFileList),
                QProcessingSkipLabel);
    }

    private void QProcessingOrderMove(int qProcessingDirection)
    {
        if (!_qProcessingOpenFlag || _qProcessingTab == Guid.Empty || _qProcessingKind != LQuireKind.LQuireKindAudio
            || _qProcessingStage.Length == 0 || QProcessingSkipState)
            return;
        byte qProcessingResult = _lProcessingItinerary.LItineraryOrderMove(
            _qProcessingTab, _qProcessingStage, qProcessingDirection, _qProcessingFileList);
        QProcessingAudioApply(qProcessingResult,
            qProcessingDirection < 0 ? QProcessingUpCaption : QProcessingDownCaption);
    }

    private void QProcessingAudioApply(byte qProcessingResult, string qProcessingCaption)
    {
        QProcessingPreviewApply(qProcessingResult is 0 or 8);
        if (qProcessingResult is 0 or 7) return;
        QProcessingFailureShow(qProcessingCaption, qProcessingResult switch
        {
            1 or 3 => "Processing.Refusal.Absence",
            4 => "Processing.Refusal.Save",
            5 => "Processing.Refusal.Disablement",
            6 => "Processing.Refusal.Boundary",
            8 => "Processing.Refusal.Propagation",
            _ => "Processing.Refusal.Other",
        });
    }

    private void QProcessingFailureShow(string qProcessingCaption, string qProcessingKey,
        string? qProcessingDetail = null)
    {
        string qProcessingMessage = _qProcessingPhrase(qProcessingKey);
        if (!string.IsNullOrWhiteSpace(qProcessingDetail)) qProcessingMessage += "\n" + qProcessingDetail;
        _qProcessingMissive.QMissiveEntranceShow(qProcessingCaption, qProcessingMessage);
    }

    private void QProcessingPreviewApply(bool qProcessingRevision)
    {
        if (qProcessingRevision && QProcessingPreviewAlteration is { } qProcessingAction)
            qProcessingAction(_qProcessingTab);
        else QProcessingEntranceUpdate();
    }
}

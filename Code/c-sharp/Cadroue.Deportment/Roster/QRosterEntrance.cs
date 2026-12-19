using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QRosterEntrance : ObservableObject
{
    private readonly Func<string, string> _qRosterGlossary;
    private readonly QIgnitionFaultReader _qRosterFault;
    private readonly LHeadcountEntrance _qRosterReader;
    private readonly LForemanEntrance _qRosterForeman;
    private readonly QMissiveEntrance _qRosterMissive;
    private readonly LQuireEntrance _qRosterQuire;
    private readonly LCellarEntrance _qRosterCellar;
    private readonly LDoormanEntrance _qRosterDoorman;
    private readonly Dictionary<Guid, bool> _qRosterExpansion = [];
    private bool _qRosterStatus;
    private bool _qRosterSuspension;
    private int _qRosterRevision;
    private Guid _qRosterTab;
    private Guid _qRosterOfferTarget;
    private LHeadcountOffer _qRosterOfferKind;
    private nuint _qRosterOfferCount;
    private bool _qRosterSharedState;
    private bool _qRosterCompletedState;
    private double? _qRosterPendingWidth;
    private double _qRosterPaneSize, _qRosterPaneMinimum, _qRosterPaneMaximum;
    private bool _qRosterPaneFlag;
    private double _qRosterListWeight = 2, _qRosterDetailWeight = 1;
    private Action<double, double>? _qRosterPaneAction;
    internal event Action<double[]>? QRosterPaneAlteration;
    [ObservableProperty] private string _qRosterSharedLabel = string.Empty;
    [ObservableProperty] private string _qRosterCompletedLabel = string.Empty;
    [ObservableProperty] private string _qRosterHeadStage = string.Empty;
    [ObservableProperty] private string _qRosterHeadPriority = string.Empty;
    [ObservableProperty] private string _qRosterHeadLength = string.Empty;
    [ObservableProperty] private string _qRosterHeadMeter = string.Empty;
    [ObservableProperty] private string _qRosterHeadPercentage = string.Empty;
    [ObservableProperty] private string _qRosterHeadState = string.Empty;
    [ObservableProperty] private string _qRosterHeadOwner = string.Empty;
    [ObservableProperty] private string _qRosterDetailTitle = string.Empty;
    [ObservableProperty] private string _qRosterSplitterCaption = string.Empty;
    [ObservableProperty] private string _qRosterRemovalLabel = string.Empty;
    [ObservableProperty] private string _qRosterNoticeWording = string.Empty;
    [ObservableProperty] private bool _qRosterNoticeState = true;
    [ObservableProperty] private bool _qRosterSharedAccess;
    [ObservableProperty] private bool _qRosterRelayAccess;
    private QRosterEntrance(
        Func<string, string> qRosterGlossary, QIgnitionFaultReader qRosterFault, LHeadcountEntrance qRosterReader,
        LForemanEntrance qRosterForeman, QMissiveEntrance qRosterMissive, LQuireEntrance qRosterQuire,
        LCellarEntrance qRosterCellar, LDoormanEntrance qRosterDoorman)
    {
        (_qRosterGlossary, _qRosterFault, _qRosterReader, _qRosterForeman, _qRosterMissive, _qRosterQuire,
            _qRosterCellar, _qRosterDoorman) =
            (qRosterGlossary, qRosterFault, qRosterReader, qRosterForeman, qRosterMissive, qRosterQuire,
            qRosterCellar, qRosterDoorman);
        QRosterExpansionAction = new RelayCommand<Guid>(QRosterExpansionToggle);
        QRosterRemoveAction = new RelayCommand<Guid>(qRosterBatch => _ = QRosterBatchRemove(_qRosterTab, qRosterBatch));
        QRosterBatchAction = new RelayCommand<Guid>(QRosterBatchSelect);
        QRosterSelectAction = new RelayCommand<Guid>(qRosterId => QRosterRowSelect(qRosterId, false, false));
        QRosterRangeAction = new RelayCommand<Guid>(qRosterId => QRosterRowSelect(qRosterId, true, false));
        QRosterInvertAction = new RelayCommand<Guid>(qRosterId => QRosterRowSelect(qRosterId, false, true));
        QRosterSpanAction = new RelayCommand<Guid>(qRosterId => QRosterRowSelect(qRosterId, true, true));
        QRosterRestartAction = new RelayCommand<Guid>(QRosterRestartRun);
        QRosterCancelAction = new RelayCommand<Guid>(QRosterCancelRun);
        QRosterRelayAction = new RelayCommand<Guid>(QRosterRelayRun);
        QRosterOpenAction = new RelayCommand<string>(QRosterFileOpen);
    }
    internal event Action? QRosterSelectionAlteration;
    public ObservableCollection<QRosterCard> QRosterCardList { get; } = [];
    public ObservableCollection<QRosterDetail> QRosterDetailList { get; } = [];
    public ObservableCollection<QRosterRelay> QRosterRelayList { get; } = [];
    public IRelayCommand<Guid> QRosterExpansionAction { get; }
    public IRelayCommand<Guid> QRosterRemoveAction { get; }
    public IRelayCommand<Guid> QRosterBatchAction { get; }
    public IRelayCommand<Guid> QRosterSelectAction { get; }
    public IRelayCommand<Guid> QRosterRangeAction { get; }
    public IRelayCommand<Guid> QRosterInvertAction { get; }
    public IRelayCommand<Guid> QRosterSpanAction { get; }
    public IRelayCommand<Guid> QRosterRestartAction { get; }
    public IRelayCommand<Guid> QRosterCancelAction { get; }
    public IRelayCommand<Guid> QRosterRelayAction { get; }
    public IRelayCommand<string> QRosterOpenAction { get; }

    public bool QRosterSharedState
    {
        get => _qRosterSharedState;
        set { if (SetProperty(ref _qRosterSharedState, value)) { QRosterSharedApply(value); } }
    }

    public bool QRosterCompletedState
    {
        get => _qRosterCompletedState;
        set { if (SetProperty(ref _qRosterCompletedState, value)) { QRosterCompletionApply(value); } }
    }

    public static QRosterEntrance QRosterEntranceCreate(
        Func<string, string> qRosterGlossary, QIgnitionFaultReader qRosterFault, LHeadcountEntrance qRosterReader,
        LForemanEntrance qRosterForeman, QMissiveEntrance qRosterMissive, LQuireEntrance qRosterQuire,
        LCellarEntrance qRosterCellar, LDoormanEntrance qRosterDoorman) =>
        new(qRosterGlossary, qRosterFault, qRosterReader, qRosterForeman, qRosterMissive, qRosterQuire,
            qRosterCellar, qRosterDoorman);

    public void QRosterEntranceOpen()
    {
        _ = SetProperty(
            ref _qRosterCompletedState,
            _qRosterCellar.LCellarEntranceRead<LCellarCompletion>().LCellarLookupEntry?.LCellarCompletionCollapse
                ?? false,
            nameof(QRosterCompletedState));
        QRosterCaptionApply();
        QRosterEntranceDraw();
        _qRosterPendingWidth = _qRosterCellar.LCellarEntranceRead("PRoster", 0, 2).LCellarLookupEntry?.LCellarPaneWidth;
    }

    public void QRosterEntranceClose()
    {
        QRosterCardList.Clear();
        QRosterDetailList.Clear();
        QRosterRelayList.Clear();
        _qRosterExpansion.Clear();
        (_qRosterTab, _qRosterStatus, _qRosterSuspension, _qRosterOfferTarget,
            _qRosterOfferKind, _qRosterOfferCount, _qRosterPendingWidth, _qRosterPaneAction) =
            (Guid.Empty, false, false, Guid.Empty, LHeadcountOffer.LHeadcountOfferAbsence, 0, null, null);
        QRosterRelayAccess = false;
    }

    public static void QRosterContextHandle(object? qRosterContext, object? qRosterItem, Action qRosterCancelAction)
    {
        if (qRosterContext is QRosterEntrance qRosterTarget
            && !qRosterTarget.QRosterOfferOpen(qRosterItem)) { qRosterCancelAction(); }
    }

    public static void QRosterPressHandle(
        object? qRosterContext, string qRosterModifiers, Action qRosterFocusAction)
    {
        if (qRosterContext is QRosterEntrance && !string.Equals(qRosterModifiers, "None", StringComparison.Ordinal))
        { qRosterFocusAction(); }
    }

    internal void QRosterPaneApply(double[] qRosterWeightList)
    {
        (_qRosterListWeight, _qRosterDetailWeight) = qRosterWeightList is [> 0, > 0]
            ? (qRosterWeightList.ElementAtOrDefault(0), qRosterWeightList.ElementAtOrDefault(1)) : (2, 1);
        _qRosterPaneFlag = qRosterWeightList.Length == 0;
        QRosterPaneDraw();
    }

    private void QRosterPaneDraw()
    {
        if (_qRosterPaneFlag && _qRosterPendingWidth is { } qRosterWidth && _qRosterPaneMaximum > _qRosterPaneMinimum)
        {
            _qRosterDetailWeight = Math.Clamp(qRosterWidth, _qRosterPaneMinimum, _qRosterPaneMaximum);
            _qRosterListWeight = _qRosterPaneSize - _qRosterDetailWeight;
            _qRosterPaneFlag = false;
        }
        _qRosterPaneAction?.Invoke(_qRosterListWeight, _qRosterDetailWeight);
    }


    public static void QRosterPaneAttach(object? qRosterContext, Action<double, double>? qRosterPaneAction)
    {
        if (qRosterContext is not QRosterEntrance qRosterTarget) return;
        qRosterTarget._qRosterPaneAction = qRosterPaneAction;
        if (qRosterPaneAction is not null) qRosterTarget.QRosterPaneDraw();
    }

    public static void QRosterSizeHandle(
        object? qRosterContext, double qRosterListWidth, double qRosterDetailWidth,
        double qRosterListMinimum, double qRosterDetailMinimum, double qRosterListWeight, double qRosterDetailWeight)
    {
        if (qRosterContext is not QRosterEntrance qRosterTarget) return;
        qRosterTarget._qRosterPaneSize = qRosterListWidth + qRosterDetailWidth;
        qRosterTarget._qRosterPaneMinimum = qRosterDetailMinimum;
        qRosterTarget._qRosterPaneMaximum = qRosterTarget._qRosterPaneSize - qRosterListMinimum;
        if (qRosterTarget._qRosterPaneAction is null) return;
        if ((qRosterListWeight, qRosterDetailWeight)
            != (qRosterTarget._qRosterListWeight, qRosterTarget._qRosterDetailWeight))
        {
            qRosterTarget._qRosterPaneFlag = false;
            (qRosterTarget._qRosterListWeight, qRosterTarget._qRosterDetailWeight) =
                (qRosterListWeight, qRosterDetailWeight);
            qRosterTarget.QRosterPaneAlteration?.Invoke([qRosterListWeight, qRosterDetailWeight]);
        }
        else if (qRosterTarget._qRosterPaneFlag && qRosterTarget._qRosterPendingWidth.HasValue)
            qRosterTarget.QRosterPaneDraw();
    }

    public void QRosterEntranceSuspend() => (_qRosterSuspension, _qRosterStatus) = (true, false);

    public void QRosterEntranceShow(Guid qRosterTab)
    {
        if (!_qRosterSuspension && _qRosterTab == qRosterTab) { return; }
        if (_qRosterTab != qRosterTab) { _qRosterExpansion.Clear(); }
        if (_qRosterSuspension) { QRosterCaptionApply(); }
        _qRosterRevision++;
        (_qRosterSuspension, _qRosterTab) = (false, qRosterTab);
        QRosterLoad();
    }

    public bool QRosterBatchRemove(Guid qRosterTab, Guid qRosterBatch)
    {
        if (!_qRosterStatus || _qRosterTab != qRosterTab) { return false; }
        int qRosterRevision = _qRosterRevision;
        LForemanGateAnswer qRosterAnswer = _qRosterForeman.LForemanBatchRemove(qRosterTab, qRosterBatch, false);
        if (qRosterAnswer.LForemanVerdict == LForemanVerdict.LForemanBatchPrompt)
        {
            if (!_qRosterMissive.QMissiveEntranceConfirm(
                    QRosterPhraseRead("Roster.Card.Remove"),
                    string.Format(QRosterPhraseRead("Roster.Card.Confirm"), qRosterAnswer.LForemanCount),
                    QRosterPhraseRead("Terms.Remove"),
                    QRosterPhraseRead("Terms.Cancel"))
                || !_qRosterStatus || qRosterRevision != _qRosterRevision)
            { return false; }
            qRosterAnswer = _qRosterForeman.LForemanBatchRemove(qRosterTab, qRosterBatch, true);
        }
        return QRosterReplyShow(qRosterAnswer);
    }
    public void QRosterBoardUpdate() { if (!_qRosterSuspension && _qRosterTab != Guid.Empty) { QRosterLoad(); } }
    private string QRosterPhraseRead(string qRosterKey) => _qRosterGlossary(qRosterKey);
    private void QRosterCaptionApply()
    {
        QRosterSharedLabel = QRosterPhraseRead("Roster.Queue.Shared");
        QRosterCompletedLabel = QRosterPhraseRead("Roster.Queue.CollapseCompleted");
        QRosterHeadStage = QRosterPhraseRead("Roster.Queue.Step");
        QRosterHeadPriority = QRosterPhraseRead("Roster.Queue.Priority");
        QRosterHeadLength = QRosterPhraseRead("Roster.Queue.Length");
        QRosterHeadMeter = QRosterPhraseRead("Roster.Queue.Progress");
        QRosterHeadPercentage = QRosterPhraseRead("Roster.Queue.Percentage");
        QRosterHeadState = QRosterPhraseRead("Roster.Queue.State");
        QRosterHeadOwner = QRosterPhraseRead("Roster.Queue.Owner");
        QRosterDetailTitle = QRosterPhraseRead("Roster.Title.JobDetail");
        QRosterSplitterCaption =
            $"{QRosterPhraseRead("Diagnosis.Feature.Resize")} {QRosterPhraseRead("Roster.Title.JobDetail")}";
        QRosterRemovalLabel = QRosterPhraseRead("Roster.Card.Remove");
    }
    private void QRosterSharedApply(bool qRosterSharing)
    { if (_qRosterStatus) { _ = QRosterReplyShow(_qRosterForeman.LForemanSharingSet(qRosterSharing)); } }
    private void QRosterCompletionApply(bool qRosterCollapse)
    { _ = _qRosterCellar.LCellarEntranceSave(new LCellarCompletion(qRosterCollapse)); QRosterEntranceDraw(); }
    private void QRosterFileOpen(string? qRosterPath)
    {
        if (string.IsNullOrWhiteSpace(qRosterPath)) { return; }
        if (!_qRosterDoorman.LDoormanFileShow(qRosterPath).LDoormanReplySuccess)
        {
            _ = _qRosterMissive.QMissiveEntranceShow(
                QRosterPhraseRead("Roster.Explorer.Failure"),
                string.Format(QRosterPhraseRead("Roster.Explorer.Notice"), qRosterPath));
        }
    }
    private void QRosterExpansionToggle(Guid qRosterBatch)
    {
        if (!_qRosterStatus) { return; }
        QRosterCard? qRosterCard = QRosterCardList.FirstOrDefault(
            qRosterItem => qRosterItem.QRosterBatch == qRosterBatch);
        if (qRosterCard is null) { return; }
        _ = _qRosterExpansion.Remove(qRosterBatch);
        _qRosterExpansion.Add(qRosterBatch, !qRosterCard.QRosterCardExpansion);
        QRosterEntranceDraw();
    }
    private void QRosterBatchSelect(Guid qRosterBatch)
    { if (_qRosterStatus) { QRosterSelectionApply(_qRosterReader.LHeadcountBatchSelect(_qRosterTab, qRosterBatch)); } }
    private void QRosterRowSelect(Guid qRosterIdentity, bool qRosterRange, bool qRosterInversion)
    {
        if (_qRosterStatus)
        {
            QRosterSelectionApply(_qRosterReader.LHeadcountEntranceSelect(
                _qRosterTab, qRosterIdentity, qRosterRange, qRosterInversion,
                QRosterWork.QRosterOrderBuild(QRosterCardList)));
        }
    }
    public bool QRosterOfferOpen(object? qRosterItem)
    {
        if (!_qRosterStatus || qRosterItem is not QRosterRow qRosterRow) { return false; }
        (LHeadcountOffer qRosterOffer, nuint qRosterCount) =
            _qRosterReader.LHeadcountOfferRead(_qRosterTab, qRosterRow.QRosterIdentity);
        string qRosterLabel = QRosterWork.QRosterOfferFormat(QRosterPhraseRead, qRosterOffer, qRosterCount);
        (_qRosterOfferTarget, _qRosterOfferKind, _qRosterOfferCount) =
            (qRosterRow.QRosterIdentity, qRosterOffer, qRosterCount);
        qRosterRow.QRosterOfferKind = qRosterOffer switch
        {
            LHeadcountOffer.LHeadcountOfferRenewal => QRosterOffer.QRosterOfferRenewal,
            LHeadcountOffer.LHeadcountOfferCancellation => QRosterOffer.QRosterOfferCancellation,
            LHeadcountOffer.LHeadcountOfferRelay => QRosterOffer.QRosterOfferRelay,
            _ => QRosterOffer.QRosterOfferAbsence,
        };
        qRosterRow.QRosterOfferLabel = qRosterLabel;
        QRosterRelayList.Clear();
        if (qRosterOffer == LHeadcountOffer.LHeadcountOfferRelay && qRosterCount > 0)
        {
            List<QRosterRelay> qRosterTargets = QRosterWork.QRosterRelayBuild(
                _qRosterQuire.LQuireTitlesRead(),
                _qRosterTab,
                qRosterTitle => QGantryEntrance.QGantryTitleRead(qRosterTitle, QRosterPhraseRead));
            foreach (QRosterRelay qRosterTarget in qRosterTargets) { QRosterRelayList.Add(qRosterTarget); }
        }
        QRosterRelayAccess = QRosterRelayList.Count > 0;
        return qRosterLabel.Length > 0;
    }
    private void QRosterRestartRun(Guid qRosterIdentity)
    {
        if (QRosterOfferCheck(qRosterIdentity))
        { _ = QRosterReplyShow(_qRosterForeman.LForemanWorkReset(_qRosterTab, qRosterIdentity)); }
    }
    private void QRosterCancelRun(Guid qRosterIdentity)
    {
        if (QRosterOfferCheck(qRosterIdentity))
        { _ = QRosterReplyShow(_qRosterForeman.LForemanWorkCancel(_qRosterTab, qRosterIdentity)); }
    }
    private void QRosterRelayRun(Guid qRosterTarget)
    {
        if (_qRosterOfferTarget == Guid.Empty || !QRosterOfferCheck(_qRosterOfferTarget)) { return; }
        LHeadcountVerdict qRosterVerdict =
            _qRosterReader.LHeadcountRelayApply(_qRosterTab, _qRosterOfferTarget, qRosterTarget);
        if (qRosterVerdict != LHeadcountVerdict.LHeadcountAcceptance)
        {
            _ = _qRosterMissive.QMissiveEntranceShow(
                QRosterPhraseRead("Roster.Title.Worklist"),
                QRosterPhraseRead(qRosterVerdict == LHeadcountVerdict.LHeadcountReasonAbsence
                    ? "Roster.Fault.Absence" : "Action.Cause.Unavailability"));
        }
        QRosterBoardUpdate();
    }
    private bool QRosterOfferCheck(Guid qRosterIdentity)
    {
        if (!_qRosterStatus) { return false; }
        if (_qRosterReader.LHeadcountOfferRead(_qRosterTab, qRosterIdentity)
            == (_qRosterOfferKind, _qRosterOfferCount))
        { return true; }
        _ = _qRosterMissive.QMissiveEntranceShow(
            QRosterPhraseRead("Roster.Title.Worklist"), QRosterPhraseRead("Roster.Fault.Absence"));
        QRosterBoardUpdate();
        return false;
    }
    private bool QRosterReplyShow(LForemanGateAnswer qRosterAnswer)
    {
        QRosterBoardUpdate();
        if (qRosterAnswer.LForemanVerdict == LForemanVerdict.LForemanAcceptance) { return true; }
        _ = _qRosterMissive.QMissiveEntranceShow(
            QRosterPhraseRead(qRosterAnswer.LForemanVerdict == LForemanVerdict.LForemanAdvisory
                ? "Console.Remove.Title" : "Roster.Title.Worklist"),
            QBinnacleEntrance.QBinnacleAnswerFormat(qRosterAnswer, QRosterPhraseRead));
        return false;
    }
    private void QRosterLoad()
    {
        _qRosterStatus = false;
        if (_qRosterTab != Guid.Empty)
        {
            _qRosterStatus = _qRosterReader.LHeadcountEntranceLoad(_qRosterTab)
                == LHeadcountVerdict.LHeadcountAcceptance;
        }
        QRosterEntranceDraw();
    }
    private void QRosterSelectionApply(LHeadcountVerdict qRosterVerdict)
    {
        if (qRosterVerdict == LHeadcountVerdict.LHeadcountAcceptance) { QRosterEntranceDraw(); }
        else { QRosterLoad(); }
        QRosterSelectionAlteration?.Invoke();
    }
    private void QRosterEntranceDraw()
    {
        LHeadcountReply<LHeadcountView?> qRosterResult =
            _qRosterStatus ? _qRosterReader.LHeadcountListRead(_qRosterTab) : default;
        LHeadcountView? qRosterList = qRosterResult.LHeadcountValue;
        QRosterSharedAccess = qRosterList is not null;
        _ = SetProperty(ref _qRosterSharedState, qRosterList?.LHeadcountSharing == true, nameof(QRosterSharedState));
        if (qRosterResult.LHeadcountVerdict != LHeadcountVerdict.LHeadcountAcceptance
            || qRosterList is not { } qRosterView)
        {
            QRosterCardList.Clear();
            QRosterDetailList.Clear();
            QRosterNoticeWording = QRosterPhraseRead(
                _qRosterTab != Guid.Empty ? "Roster.Fault.Absence" : "Roster.Empty.Notice");
            QRosterNoticeState = true;
            return;
        }
        QRosterWork.QRosterCardsSync(
            QRosterCardList, qRosterView.LHeadcountSheetList,
            _qRosterExpansion, QRosterCompletedState, QRosterPhraseRead);
        LHeadcountReply<LHeadcountDetail?> qRosterDetail = _qRosterReader.LHeadcountDetailRead(_qRosterTab);
        List<QRosterDetail> qRosterItems =
            QRosterOverview.QRosterDetailBuild(qRosterDetail.LHeadcountValue, QRosterPhraseRead, _qRosterFault);
        QRosterOverview.QRosterDetailsSync(QRosterDetailList, qRosterItems);
        QRosterNoticeState = qRosterItems.Count == 0;
        if (QRosterNoticeState)
        {
            QRosterNoticeWording = QRosterPhraseRead(
                qRosterDetail.LHeadcountVerdict == LHeadcountVerdict.LHeadcountReasonUnavailability
                    ? "Roster.Fault.Absence" : "Roster.Empty.Notice");
        }
    }
}

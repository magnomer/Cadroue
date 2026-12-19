using System.Collections.ObjectModel;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QStarterEntrance : ObservableObject
{
    private readonly LSortieEntrance _qStarterRoute;
    private readonly LWeirEntrance _qStarterWeir;
    private readonly LQuireEntrance _qStarterQuire;
    private readonly Func<string, string> _qStarterGlossary;
    private readonly Dictionary<int, LSortieOption> _qStarterTargets = [];
    private bool _qStarterOpenFlag, _qStarterSuspension, _qStarterAutoState, _qStarterChannelState;
    private Guid _qStarterIdentity;
    private ulong _qStarterSerial, _qStarterPage, _qStarterPendingSerial;
    private string _qStarterRefusalMessage = string.Empty, _qStarterSettingMessage = string.Empty,
        _qStarterActionMessage = string.Empty, _qStarterReceiptMessage = string.Empty;

    [ObservableProperty] private string _qStarterListLabel = string.Empty;
    [ObservableProperty] private string _qStarterAllLabel = string.Empty;
    [ObservableProperty] private string _qStarterAllCaption = string.Empty;
    [ObservableProperty] private string _qStarterExecuteLabel = string.Empty;
    [ObservableProperty] private string _qStarterRelayLabel = string.Empty;
    [ObservableProperty] private string _qStarterRelayCaption = string.Empty;
    [ObservableProperty] private string _qStarterRelayTip = string.Empty;
    [ObservableProperty] private QStarterKind _qStarterRelayKind;
    [ObservableProperty] private bool _qStarterRelayState;
    [ObservableProperty] private bool _qStarterAutoVisibility;
    [ObservableProperty] private bool _qStarterTrayState;
    [ObservableProperty] private string _qStarterAutoLabel = string.Empty;
    [ObservableProperty] private string _qStarterAutoTip = string.Empty;
    [ObservableProperty] private bool _qStarterActionAccess;
    [ObservableProperty] private string _qStarterNoticeWording = string.Empty;
    [ObservableProperty] private bool _qStarterNoticeState;
    [ObservableProperty] private string _qStarterDetailLabel = string.Empty;
    [ObservableProperty] private string _qStarterDetailCaption = string.Empty;
    [ObservableProperty] private string _qStarterDetailHeader = string.Empty;
    [ObservableProperty] private bool _qStarterDetailAccess;
    [ObservableProperty] private bool _qStarterDetailState;
    [ObservableProperty] private string _qStarterCloseLabel = string.Empty;
    [ObservableProperty] private string _qStarterPreviousLabel = string.Empty;
    [ObservableProperty] private string _qStarterNextLabel = string.Empty;
    [ObservableProperty] private string _qStarterPageWording = string.Empty;
    [ObservableProperty] private bool _qStarterPreviousAccess;
    [ObservableProperty] private bool _qStarterNextAccess;

    public event Action? QStarterBoardAlteration;

    private QStarterEntrance(
        LSortieEntrance qStarterRoute, LWeirEntrance qStarterWeir,
        LQuireEntrance qStarterQuire, Func<string, string> qStarterGlossary)
    {
        (_qStarterRoute, _qStarterWeir, _qStarterQuire, _qStarterGlossary) =
            (qStarterRoute, qStarterWeir, qStarterQuire, qStarterGlossary);
        QStarterListAction = new RelayCommand(() => QStarterGestureRun(LSortieGesture.LSortieQueuedGesture));
        QStarterAllAction = new RelayCommand(QStarterTotalityRun);
        QStarterExecuteAction = new RelayCommand(() => QStarterGestureRun(LSortieGesture.LSortieUrgentGesture));
        QStarterRelayAction = new RelayCommand(QStarterRelayOpen);
        QStarterTargetAction = new RelayCommand<int>(QStarterTargetSelect);
        QStarterDetailAction = new RelayCommand(QStarterDetailToggle);
        QStarterCloseAction = new RelayCommand(QStarterDetailClose);
        QStarterPreviousAction = new RelayCommand(() => QStarterPageShow(_qStarterPage - 1));
        QStarterNextAction = new RelayCommand(() => QStarterPageShow(_qStarterPage + 1));
    }

    public static void QStarterTrayOpen(object? qStarterContext, Action qStarterFocusAction)
    { if (qStarterContext is QStarterEntrance { QStarterDetailState: true }) { qStarterFocusAction(); } }

    public static void QStarterKeyHandle(object? qStarterContext, string qStarterKey, Action qStarterHandleAction)
    {
        if (qStarterContext is not QStarterEntrance { QStarterDetailState: true } qStarterTarget
            || !string.Equals(qStarterKey, "Escape", StringComparison.Ordinal)) { return; }
        qStarterTarget.QStarterDetailState = false;
        qStarterHandleAction();
    }

    public ObservableCollection<QStarterOption> QStarterOptionList { get; } = [];
    public ObservableCollection<string> QStarterDetailList { get; } = [];
    public IRelayCommand QStarterListAction { get; }
    public IRelayCommand QStarterAllAction { get; }
    public IRelayCommand QStarterExecuteAction { get; }
    public IRelayCommand QStarterRelayAction { get; }
    public IRelayCommand<int> QStarterTargetAction { get; }
    public IRelayCommand QStarterDetailAction { get; }
    public IRelayCommand QStarterCloseAction { get; }
    public IRelayCommand QStarterPreviousAction { get; }
    public IRelayCommand QStarterNextAction { get; }

    public bool QStarterAutoState
    {
        get => _qStarterAutoState;
        set { if (SetProperty(ref _qStarterAutoState, value)) { QStarterAutoApply(value); } }
    }

    public static QStarterEntrance QStarterEntranceCreate(
        LSortieEntrance qStarterRoute, LWeirEntrance qStarterWeir,
        LQuireEntrance qStarterQuire, Func<string, string> qStarterGlossary) =>
        new(qStarterRoute, qStarterWeir, qStarterQuire, qStarterGlossary);

    public void QStarterEntranceOpen()
    {
        if (_qStarterOpenFlag) { return; }
        _qStarterOpenFlag = true;
        QStarterCaptionApply();
        QStarterEntranceDraw();
    }

    public void QStarterEntranceClose()
    {
        if (!_qStarterOpenFlag) { return; }
        QStarterEntranceSelect(Guid.Empty);
        _qStarterOpenFlag = _qStarterSuspension = false;
        _qStarterIdentity = Guid.Empty;
    }

    public void QStarterEntranceSuspend() { _qStarterSuspension = true; QStarterEntranceDraw(); }

    public void QStarterEntranceSelect(Guid qStarterIdentity)
    {
        if (!_qStarterOpenFlag) { return; }
        if (_qStarterIdentity != qStarterIdentity || qStarterIdentity == Guid.Empty)
        {
            _qStarterRefusalMessage = _qStarterSettingMessage = _qStarterActionMessage = string.Empty;
            QStarterDetailClear();
        }

        _qStarterSuspension = false;
        _qStarterIdentity = qStarterIdentity;
        QStarterEntranceDraw();
        QStarterEntranceUpdate();
    }

    public void QStarterEntranceUpdate()
    {
        if (!QStarterSelectionCheck() || !_qStarterOpenFlag) { return; }
        if (QStarterReceiptRead(0, 0) is not { } qStarterEntry) { return; }
        if (qStarterEntry.LSortiePendingTab == _qStarterIdentity)
        {
            QStarterPendingShow(qStarterEntry.LSortiePendingSerial);
            return;
        }

        if (qStarterEntry.LSortieTab != _qStarterIdentity || qStarterEntry.LSortieSerial == 0)
        {
            if (_qStarterSerial != 0 || _qStarterPendingSerial != 0) { QStarterDetailClear(); }
            return;
        }

        if (_qStarterSerial == qStarterEntry.LSortieSerial
            || QStarterReceiptRead(qStarterEntry.LSortieSerial, 0) is not
            { LSortieKind: LSortieReceiptKind.LSortieReceiptSummary } qStarterReceipt) { return; }
        QStarterDetailClear(qStarterReceipt.LSortieSerial);
        _qStarterActionMessage = string.Empty;
        QStarterNoticeShow(QStarterCourse.QStarterCountFormat(qStarterReceipt, _qStarterGlossary));
        if (qStarterReceipt.LSortieTotal > 0 && QStarterReceiptRead(_qStarterSerial, 1) is
            { LSortieKind: LSortieReceiptKind.LSortieReceiptPage, LSortieRowList.Length: > 0 })
        { _qStarterPage = 1; QStarterNoticeApply(); }
    }

    private bool QStarterSelectionCheck() => !_qStarterSuspension && _qStarterIdentity != Guid.Empty;
    private string QStarterPhraseRead(string qStarterKey) => _qStarterGlossary(qStarterKey);

    private string QStarterTitleRead() => QGantryEntrance.QGantryTitleRead(
        _qStarterQuire.LQuireTitlesRead().FirstOrDefault(
            qStarterTab => qStarterTab.LQuireIdentity == _qStarterIdentity),
        _qStarterGlossary);

    private void QStarterCaptionApply()
    {
        QStarterListLabel = QStarterPhraseRead("Action.AddList");
        QStarterAllLabel = QStarterPhraseRead("Action.AddAll");
        QStarterAllCaption = QStarterPhraseRead("Action.AddAll.Tooltip");
        QStarterExecuteLabel = QStarterPhraseRead("Action.Execute");
        QStarterRelayTip = QStarterPhraseRead("Action.Relay.Tooltip");
        QStarterRelayCaption = QStarterPhraseRead("Action.Relay.Name");
        QStarterAutoLabel = QStarterPhraseRead("Action.AutoRelay.Label");
        QStarterAutoTip = QStarterPhraseRead("Action.AutoRelay.Tooltip");
        QStarterDetailLabel = QStarterPhraseRead("Action.All.Detail");
        QStarterDetailCaption = QStarterPhraseRead("Action.All.DetailName");
        QStarterCloseLabel = QStarterPhraseRead("Action.All.DetailClose");
        QStarterPreviousLabel = QStarterPhraseRead("Action.All.DetailPrevious");
        QStarterNextLabel = QStarterPhraseRead("Action.All.DetailNext");
    }

    private void QStarterRelayOpen() => QStarterTrayState = true;

    private void QStarterTargetSelect(int qStarterIndex)
    {
        if (!QStarterSelectionCheck()
            || !_qStarterTargets.TryGetValue(qStarterIndex, out LSortieOption qStarterTarget))
        { return; }
        QStarterSettingApply(_qStarterRoute.LSortieTargetSelect(
            _qStarterIdentity, qStarterTarget.LSortieTargetKind, qStarterTarget.LSortieTargetTab, out _));
    }

    private void QStarterAutoApply(bool qStarterValue)
    {
        if (QStarterSelectionCheck() && QStarterAutoVisibility)
        { QStarterSettingApply(_qStarterRoute.LSortieAutomationSet(_qStarterIdentity, qStarterValue, out _)); }
    }

    private void QStarterDetailToggle()
    {
        if (QStarterDetailState) { QStarterDetailClose(); return; }
        if (QStarterDetailAccess) { QStarterDetailState = QStarterPageShow(_qStarterPage); }
    }

    private void QStarterDetailClose() => QStarterDetailState = false;

    private void QStarterGestureRun(LSortieGesture qStarterGesture)
    {
        if (!QStarterSelectionCheck()) { return; }
        if (_qStarterChannelState)
        {
            QStarterChannelRun(qStarterGesture == LSortieGesture.LSortieUrgentGesture
                ? LWeirGesture.LWeirGestureExecution : LWeirGesture.LWeirGestureList);
            return;
        }
        LSortieResult qStarterResult = _qStarterRoute.LSortieEntranceStart(
            _qStarterIdentity, QStarterTitleRead(), qStarterGesture, out nuint qStarterCount);
        QStarterActionShow(QStarterCourse.QStarterResultRead(
            qStarterResult, qStarterCount, _qStarterGlossary, qStarterGesture));
        if (qStarterResult != LSortieResult.LSortieAcceptance) { return; }
        QStarterEntranceUpdate();
        if (qStarterCount > 0) { QStarterBoardAlteration?.Invoke(); }
    }

    private void QStarterTotalityRun()
    {
        if (!QStarterSelectionCheck()) { return; }
        if (_qStarterChannelState) { QStarterChannelRun(LWeirGesture.LWeirGestureTotality); return; }
        LSortieAdmission qStarterAdmission =
            _qStarterRoute.LSortieTotalityStart(_qStarterIdentity, QStarterTitleRead());
        if (qStarterAdmission.LSortieResult != LSortieResult.LSortieAcceptance)
        {
            QStarterActionShow(QStarterCourse.QStarterResultRead(
                qStarterAdmission.LSortieResult, 0, _qStarterGlossary));
            return;
        }
        _qStarterActionMessage = _qStarterSettingMessage = string.Empty;
        QStarterPendingShow(qStarterAdmission.LSortieSerial);
    }

    private void QStarterChannelRun(LWeirGesture qStarterGesture)
    {
        LWeirRunSummary qStarterSummary = _qStarterWeir.LWeirEntranceRun(_qStarterIdentity, qStarterGesture);
        if (qStarterSummary.LWeirVerdict == LWeirVerdict.LWeirAcceptance) { QStarterBoardAlteration?.Invoke(); }
        QStarterActionShow(QStarterCourse.QStarterChannelFormat(qStarterSummary, _qStarterGlossary));
    }

    private void QStarterPendingShow(ulong qStarterPendingSerial)
    {
        if (_qStarterPendingSerial != qStarterPendingSerial) { QStarterDetailClear(); }
        _qStarterPendingSerial = qStarterPendingSerial;
        QStarterNoticeShow(QStarterPhraseRead("Action.All.Pending"));
    }

    private LSortieReceipt? QStarterReceiptRead(ulong qStarterSerial, ulong qStarterPage)
    {
        if (_qStarterRoute.LSortieReceiptRead(qStarterSerial, qStarterPage, out LSortieReceipt? qStarterReceipt)
            != LSortieResult.LSortieAcceptance || qStarterReceipt is null)
        {
            QStarterNoticeShow(QStarterPhraseRead("Action.All.Fault"));
            return null;
        }

        if (qStarterReceipt.LSortieKind == LSortieReceiptKind.LSortieReceiptSupersession)
        {
            QStarterDetailClear();
            QStarterNoticeShow(QStarterPhraseRead("Action.All.DetailExpired"));
            return null;
        }

        if (_qStarterSuspension || !_qStarterOpenFlag) { return null; }
        return qStarterReceipt;
    }

    private bool QStarterPageShow(ulong qStarterPage)
    {
        if (QStarterReceiptRead(_qStarterSerial, qStarterPage) is not
            { LSortieKind: LSortieReceiptKind.LSortieReceiptPage } qStarterReceipt) { return false; }
        _qStarterPage = qStarterReceipt.LSortieRowList.Length > 0 ? qStarterPage : 0;
        ulong qStarterPageCount = qStarterReceipt.LSortiePageCount;
        QStarterDetailHeader = string.Format(QStarterPhraseRead("Action.All.DetailHeader"), _qStarterSerial);
        QStarterDetailList.Clear();
        foreach (LSortieRow qStarterRow in qStarterReceipt.LSortieRowList)
        { QStarterDetailList.Add(QStarterCourse.QStarterRowFormat(qStarterRow, _qStarterGlossary)); }
        QStarterPageWording = string.Format(
            QStarterPhraseRead("Action.All.DetailPage"), qStarterPage, qStarterPageCount);
        QStarterPreviousAccess = qStarterPage > 1;
        QStarterNextAccess = qStarterPage < qStarterPageCount;
        QStarterNoticeApply();
        return QStarterDetailAccess;
    }

    private void QStarterSettingApply(LSortieVerdict qStarterVerdict)
    {
        _qStarterSettingMessage = QStarterCourse.QStarterReplyRead(qStarterVerdict, _qStarterGlossary);
        QStarterEntranceDraw();
    }

    private void QStarterActionShow(string qStarterMessage)
    {
        if (_qStarterSuspension || !_qStarterOpenFlag) { return; }
        _qStarterActionMessage = qStarterMessage;
        _qStarterSettingMessage = string.Empty;
        if (_qStarterPendingSerial == 0) { QStarterDetailClear(_qStarterSerial); }
        else { QStarterNoticeApply(); }
    }

    private void QStarterNoticeShow(string qStarterMessage)
    {
        if (_qStarterSuspension || !_qStarterOpenFlag) { return; }
        _qStarterReceiptMessage = qStarterMessage;
        QStarterNoticeApply();
    }

    private void QStarterNoticeApply()
    {
        if (_qStarterSuspension) { QStarterDetailState = false; }
        QStarterNoticeWording = _qStarterSuspension
            ? string.Empty
            : QStarterCourse.QStarterNoticeBuild(
                _qStarterRefusalMessage, _qStarterSettingMessage, _qStarterActionMessage, _qStarterReceiptMessage);
        QStarterNoticeState = !_qStarterSuspension && QStarterNoticeWording.Length > 0;
        QStarterDetailAccess = !_qStarterSuspension && _qStarterPage > 0;
    }

    private void QStarterDetailClear(ulong qStarterSerial = 0)
    {
        _qStarterSerial = qStarterSerial;
        _qStarterPendingSerial = 0;
        _qStarterReceiptMessage = string.Empty;
        _qStarterPage = 0;
        QStarterDetailState = false;
        QStarterDetailList.Clear();
        QStarterDetailHeader = string.Empty;
        QStarterPageWording = string.Empty;
        QStarterPreviousAccess = false;
        QStarterNextAccess = false;
        QStarterNoticeApply();
    }

    private void QStarterEntranceDraw()
    {
        if (!_qStarterOpenFlag) { return; }
        LSortieFace? qStarterReply = QStarterSelectionCheck()
            ? _qStarterRoute.LSortieEntranceRead(_qStarterIdentity) : null;
        QStarterTrayState = false;
        _qStarterTargets.Clear();
        QStarterOptionList.Clear();
        _qStarterRefusalMessage = qStarterReply is { } qStarterFace
            ? QStarterCourse.QStarterReplyRead(qStarterFace.LSortieVerdict, _qStarterGlossary) : string.Empty;
        bool qStarterVisibility = qStarterReply?.LSortieVisibility == true;
        bool qStarterAutoVisibility = qStarterReply?.LSortieAutoVisibility == true;
        _qStarterChannelState = qStarterReply is { LSortieVerdict: LSortieVerdict.LSortieAcceptance }
            && !qStarterVisibility && qStarterAutoVisibility;
        QStarterActionAccess = !_qStarterSuspension && qStarterReply is
        { LSortieVerdict: LSortieVerdict.LSortieAcceptance }
            && (qStarterVisibility || qStarterAutoVisibility);
        QStarterAllCaption = QStarterCourse.QStarterTipRead(_qStarterChannelState,
            _qStarterQuire.LQuireTitlesRead().FirstOrDefault(
                qStarterTab => qStarterTab.LQuireIdentity == _qStarterIdentity), _qStarterGlossary);
        QStarterNoticeApply();

        string qStarterSelectedLabel = string.Empty;
        QStarterKind qStarterSelectedKind = QStarterKind.QStarterKindAbsence;
        if (qStarterReply is LSortieFace { LSortieVisibility: true } qStarterVisibleFace)
        {
            foreach (LSortieOption qStarterOption in qStarterVisibleFace.LSortieOptionList)
            {
                bool qStarterSelection = qStarterVisibleFace.LSortieTargetKind == qStarterOption.LSortieTargetKind
                    && qStarterVisibleFace.LSortieTargetTab == qStarterOption.LSortieTargetTab;
                string qStarterCaption = QStarterOptionRead(qStarterOption);
                QStarterKind qStarterKind = qStarterOption.LSortieKindPresence
                    ? QStarterCourse.QStarterKindRead(qStarterOption.LSortieKind) : QStarterKind.QStarterKindAbsence;
                int qStarterIndex = _qStarterTargets.Count;
                _qStarterTargets.Add(qStarterIndex, qStarterOption);
                QStarterOptionList.Add(new(qStarterIndex, qStarterCaption, qStarterKind, qStarterSelection));
                if (qStarterSelection)
                { (qStarterSelectedLabel, qStarterSelectedKind) = (qStarterCaption, qStarterKind); }
            }
        }
        (QStarterRelayState, QStarterAutoVisibility, QStarterRelayLabel, QStarterRelayKind) = (
            qStarterVisibility, qStarterAutoVisibility, qStarterVisibility ? qStarterSelectedLabel : string.Empty,
            qStarterVisibility ? qStarterSelectedKind : QStarterKind.QStarterKindAbsence);
        _ = SetProperty(ref _qStarterAutoState, qStarterReply?.LSortieAutomation ?? false, nameof(QStarterAutoState));
    }

    private string QStarterOptionRead(LSortieOption qStarterOption) => qStarterOption.LSortieTargetKind switch
    {
        LSortieTargetKind.LSortieTargetAbsence => QStarterPhraseRead("Action.Relay.None"),
        LSortieTargetKind.LSortieTargetEnding => QStarterPhraseRead("Action.Relay.Finish"),
        _ => QGantryEntrance.QGantryTitleRead(new(qStarterOption.LSortieTargetTab, qStarterOption.LSortieKind,
            qStarterOption.LSortieNamePresence, qStarterOption.LSortieName, qStarterOption.LSortieOrdinalPresence,
            qStarterOption.LSortieOrdinal, false), _qStarterGlossary),
    };
}

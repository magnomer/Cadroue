using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QMonocleEntrance(
    LRegimenEntrance lMonocleRegimen, LItineraryEntrance lMonocleItinerary, LTurntableEntrance? lMonocleTurntable,
    QRosetteEntrance qMonocleRosette, LClockEntrance lMonocleClock,
    Func<string, string>? lMonoclePhrase, bool lMonocleFlyleaf = false) : ObservableObject
{
    private readonly QMonocleGesture _qMonocleGesture = new();
    private readonly QMonocleCrop _qMonocleCrop = new(QMonocleRule.QMonoclePhraseBuild(lMonoclePhrase));
    private readonly QMonocleAudio _qMonocleAudio = new(QMonocleRule.QMonoclePhraseBuild(lMonoclePhrase));
    private readonly QMonocleTone _qMonocleTone = new(QMonocleRule.QMonoclePhraseBuild(lMonoclePhrase));
    private readonly QMonocleCurve _qMonocleCurve = new(QMonocleRule.QMonoclePhraseBuild(lMonoclePhrase));
    private readonly QMonocleBalance _qMonocleBalance = new(QMonocleRule.QMonoclePhraseBuild(lMonoclePhrase));
    private readonly Dictionary<int, IRelayCommand> _qMonocleActionMap = [];
    private Action? _qMonocleTimer; private SynchronizationContext? _qMonocleContext;
    private IRelayCommand<string>? _qMonocleOriginAction; private IRelayCommand<int>? _qMonocleRemoveAction;
    private Guid _qMonocleTab; private uint _qMonocleSection; private string[] _qMonocleFileList = [];
    private string _qMonocleStage = string.Empty, _qMonocleSource = string.Empty;
    private bool _qMonocleAudioMode, _qMonocleOpenFlag, _qMonocleClosure;
    [ObservableProperty] private bool _qMonocleCollapseState, _qMonocleFooterPresence, _qMonocleVacancyPresence = true;
    [ObservableProperty] private bool _qMonocleActivation, _qMonocleApplyAccess;
    [ObservableProperty] private bool _qMonoclePersistence, _qMonoclePersistAccess;
    [ObservableProperty] private string _qMonocleTitle = "", _qMonocleVacancy = "", _qMonoclePanel = "";
    [ObservableProperty] private string _qMonocleHideCaption = string.Empty, _qMonocleShowCaption = string.Empty;
    [ObservableProperty] private string _qMonocleApplyCaption = string.Empty, _qMonoclePersistCaption = string.Empty;
    [ObservableProperty] private string? _qMonocleApplyTip, _qMonoclePersistTip;
    public QRosetteEntrance QMonocleRosette => qMonocleRosette;
    public QMonocleCropState QMonocleCrop => _qMonocleCrop.QMonocleState;
    public QMonocleGestureState QMonocleGesture => _qMonocleGesture.QMonocleState;
    public QMonocleAudioState QMonocleAudio => _qMonocleAudio.QMonocleState;
    public QMonocleCurveState QMonocleCurve => _qMonocleCurve.QMonocleState;
    public QMonocleBalanceState QMonocleBalance => _qMonocleBalance.QMonocleState;
    public QMonocleToneState QMonocleTone => _qMonocleTone.QMonocleState;
    public IRelayCommand QMonocleHideAction => QMonocleActionRead(0, () => QMonocleCollapseSet(true));
    public IRelayCommand QMonocleShowAction => QMonocleActionRead(1, () => QMonocleCollapseSet(false));
    public IRelayCommand QMonocleApplyAction => QMonocleActionRead(2, () => QMonocleHeaderToggle(false));
    public IRelayCommand QMonoclePersistAction => QMonocleActionRead(3, () => QMonocleHeaderToggle(true));
    public IRelayCommand QMonocleDrawAction => QMonocleActionRead(4, _qMonocleCrop.QMonocleDrawToggle);
    public IRelayCommand QMonocleHorizontalAction => QMonocleFlagRead(5, "horizontal");
    public IRelayCommand QMonocleVerticalAction => QMonocleFlagRead(6, "vertical");
    public IRelayCommand QMonocleFixedAction => QMonocleFlagRead(7, "fixed");
    public IRelayCommand QMonocleLenientAction => QMonocleFlagRead(8, "lenient");
    public IRelayCommand QMonocleFlagAction => QMonocleActionRead(9, _qMonocleAudio.QMonocleFlagToggle);
    public IRelayCommand QMonocleInsertAction => QMonocleActionRead(10, _qMonocleAudio.QMonocleBandAdd);
    public IRelayCommand<int> QMonocleRemoveAction =>
        _qMonocleRemoveAction ??= new RelayCommand<int>(_qMonocleAudio.QMonocleBandRemove);
    public IRelayCommand QMonocleDeleteAction => QMonocleActionRead(11, _qMonocleCurve.QMonoclePointRemove);
    public IRelayCommand QMonocleChannelAction => QMonocleActionRead(12, () => QMonocleChannelReset("channel"));
    public IRelayCommand QMonocleResetAction => QMonocleActionRead(13, QMonocleStageReset);
    public IRelayCommand QMonocleGreyAction => QMonocleActionRead(14,
        () => _qMonocleGesture.QMonocleGestureDraw(lMonocleRegimen.LRegimenEntranceRead(_qMonocleTab), 3));
    public IRelayCommand QMonocleWhiteAction => QMonocleActionRead(15,
        () => _qMonocleGesture.QMonocleGestureDraw(lMonocleRegimen.LRegimenEntranceRead(_qMonocleTab), 4));
    public IRelayCommand<string> QMonocleOriginAction =>
        _qMonocleOriginAction ??= new RelayCommand<string>(_qMonocleTone.QMonocleFieldReset);
    internal event Action<Guid, bool>? QMonoclePreviewAlteration;
    public event Action<bool>? QMonocleCollapseAlteration;
    internal void QMonocleFileSet(Guid lMonocleTab, string[] lMonocleFileList) =>
        _qMonocleFileList = lMonocleTab == _qMonocleTab ? lMonocleFileList : [];
    public void QMonocleEntranceOpen()
    {
        if (_qMonocleOpenFlag || _qMonocleClosure) return;
        (_qMonocleOpenFlag, _qMonocleContext) = (true, SynchronizationContext.Current);
        (QMonocleTitle, QMonocleVacancy, QMonocleHideCaption, QMonocleShowCaption, QMonoclePersistCaption) = (
            QMonoclePhraseRead("Inspector.Header.Title"), QMonoclePhraseRead("Inspector.Empty.Notice"),
            QMonoclePhraseRead("Inspector.Panel.HideTooltip"), QMonoclePhraseRead("Inspector.Panel.ShowTooltip"),
            QMonoclePhraseRead("Inspector.Common.Persistent"));
        _qMonocleGesture.QMonocleGestureOpen(this, _qMonocleBalance.QMonoclePickerSet);
        _qMonocleCrop.QMonocleCropOpen(this); _qMonocleAudio.QMonocleAudioOpen(this);
        _qMonocleCurve.QMonocleCurveOpen(this); _qMonocleTone.QMonocleToneOpen(this);
        _qMonocleBalance.QMonocleBalanceOpen(this); qMonocleRosette.QRosetteEntrancePress += QMonocleWheelHandle;
        qMonocleRosette.QRosetteEntranceOpen(new(
            QMonoclePhraseRead("Inspector.Step.Whitebalance"), QMonoclePhraseRead("Terms.Brightness")));
        if (lMonocleTurntable is not null) lMonocleTurntable.LTurntableEntranceAlteration += QMonocleTurnHandle;
    }
    public static void QMonocleCurveStart(object? lMonocleContext, double lMonocleAbscissa, double lMonocleOrdinate,
        Func<bool> lMonocleCapture, Action lMonocleReleaseAction, Action lMonocleHandleAction) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleCurve.QMonocleCurveStart(
            lMonocleAbscissa, lMonocleOrdinate, lMonocleCapture, lMonocleReleaseAction, lMonocleHandleAction);
    public static void QMonocleCurveMove(object? lMonocleContext, double lMonocleAbscissa, double lMonocleOrdinate,
        string lMonocleButton, Action lMonocleReleaseAction) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleCurve.QMonocleCurveMove(
            lMonocleAbscissa, lMonocleOrdinate, lMonocleButton, lMonocleReleaseAction);
    public static void QMonocleCurveFinish(
        object? lMonocleContext, Action lMonocleReleaseAction, Action lMonocleHandleAction) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleCurve.QMonocleCurveFinish(
            lMonocleReleaseAction, lMonocleHandleAction);
    public static void QMonocleCurveCancel(object? lMonocleContext) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleCurve.QMonocleCurveCancel();
    public static void QMonocleFocusSet(object? lMonocleContext, object? lMonoclePresence) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleCrop.QMonocleFocusSet(lMonoclePresence);
    public static void QMonocleStageSet(
        object? lMonocleContext, double lMonocleWidth, double lMonocleHeight, bool lMonoclePresence) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleGesture.QMonocleStageSet(
            lMonocleWidth, lMonocleHeight, lMonoclePresence);
    public void QMonocleKeyHandle(string lMonocleKey, Action lMonocleHandleAction) =>
        _qMonocleGesture.QMonocleKeyHandle(lMonocleKey, lMonocleHandleAction);
    public static void QMonocleGestureStart(object? lMonocleContext, double lMonocleAbscissa, double lMonocleOrdinate,
        Func<bool> lMonocleCapture, Action lMonocleHandleAction) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleGesture.QMonocleGestureStart(
            lMonocleAbscissa, lMonocleOrdinate, lMonocleCapture, lMonocleHandleAction);
    public static void QMonocleGestureMove(object? lMonocleContext, double lMonocleAbscissa, double lMonocleOrdinate) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleGesture.QMonocleGestureMove(
            lMonocleAbscissa, lMonocleOrdinate);
    public static void QMonocleGestureRelease(object? lMonocleContext, double lMonocleAbscissa, double lMonocleOrdinate,
        Action lMonocleReleaseAction, Action lMonocleHandleAction) =>
        (lMonocleContext as QMonocleEntrance)?._qMonocleGesture.QMonocleGestureRelease(
            lMonocleAbscissa, lMonocleOrdinate, lMonocleReleaseAction, lMonocleHandleAction);
    public static void QMonocleGestureCancel(object? lMonocleContext) =>
        (lMonocleContext as QMonocleEntrance)?.QMonocleGestureCancel();
    public void QMonocleGestureCancel() => _qMonocleGesture.QMonocleGestureCancel();
    public void QMonocleCollapseSet(bool lMonocleFlag)
    { QMonocleCollapseState = lMonocleFlag; QMonocleCollapseAlteration?.Invoke(lMonocleFlag); }
    public void QMonocleEntranceClose()
    {
        if (_qMonocleClosure) return;
        (_qMonocleClosure, _qMonocleOpenFlag) = (true, false); _qMonocleGesture.QMonocleGestureCancel();
        if (lMonocleTurntable is not null) lMonocleTurntable.LTurntableEntranceAlteration -= QMonocleTurnHandle;
        qMonocleRosette.QRosetteEntrancePress -= QMonocleWheelHandle; _qMonocleCrop.QMonocleCropClose();
        _qMonocleBalance.QMonocleBalanceClose(); _qMonocleTone.QMonocleToneClose(); _qMonocleCurve.QMonocleCurveClose();
        QMonocleHistogramClear(); _qMonocleAudio.QMonocleAudioClose();
        qMonocleRosette.QRosetteEntranceClose(); QMonoclePanel = string.Empty;
    }
    internal void QMonocleHeaderSet(
        string lMonoclePanel, uint lMonocleSection, bool lMonocleActivation, bool lMonocleApplyAccess,
        bool lMonoclePersistence, bool lMonoclePersistAccess, string? lMonocleApplyCaption = null,
        string? lMonocleApplyTip = null, string? lMonoclePersistTip = null) =>
        (_qMonocleSection, QMonoclePanel, QMonocleApplyTip, QMonoclePersistTip, QMonocleApplyCaption,
            QMonocleActivation, QMonocleApplyAccess, QMonoclePersistence, QMonoclePersistAccess) = (
            lMonocleSection, lMonoclePanel, lMonocleApplyTip, lMonoclePersistTip,
            lMonocleApplyCaption ?? QMonoclePhraseRead("Inspector.Common.Apply"),
            lMonocleActivation, lMonocleApplyAccess, lMonoclePersistence, lMonoclePersistAccess);
    internal LRegimenView? QMonocleCapabilityUpdate(Guid lMonocleTab, string? lMonoclePath = null)
    {
        lMonoclePath ??= _qMonocleSource;
        if (_qMonocleClosure || _qMonocleAudioMode || lMonocleTab == Guid.Empty || lMonocleTab != _qMonocleTab
            || _qMonocleStage is "crop" or "skip" || lMonoclePath != _qMonocleSource) return null;
        var lMonocleSheet = lMonocleRegimen.LRegimenEntranceRead(lMonocleTab);
        bool lMonocleSource = lMonocleSheet.LRegimenPath == lMonoclePath
            && (lMonocleSheet.LRegimenPathPresence || lMonoclePath.Length == 0);
        if (lMonocleSheet.LRegimenPresence && lMonocleSource) QMonocleStageDraw(_qMonocleStage, lMonocleSheet);
        return lMonocleSheet;
    }
    internal void QMonocleEntranceUpdate() => QMonocleCapabilityUpdate(_qMonocleTab);
    internal void QMonocleDrawingCancel() => _qMonocleCrop.QMonocleDrawingCancel();
    internal static string QMonoclePercentFormat(double lMonocleValue) =>
        LNumeralEntrance.LNumeralPercentFormat(lMonocleValue);
    internal static (double, double)[] QMonocleHistogramBuild(ReadOnlySpan<uint> lMonocleHistogram) =>
        LNumeralEntrance.LNumeralHistogramBuild(lMonocleHistogram);
    private IRelayCommand QMonocleActionRead(int lMonocleSlot, Action lMonocleAction) =>
        QMonocleRule.QMonocleActionRead(_qMonocleActionMap, lMonocleSlot, lMonocleAction);
    private IRelayCommand QMonocleFlagRead(int lMonocleSlot, string lMonocleFlag) =>
        QMonocleActionRead(lMonocleSlot, () => _qMonocleCrop.QMonocleFlagToggle(lMonocleFlag));
    private void QMonocleHeaderToggle(bool lMonoclePersistence)
    {
        if (QMonoclePanel.Length == 0) return;
        bool lMonocleFlag = !(lMonoclePersistence ? QMonoclePersistence : QMonocleActivation);
        if (_qMonocleAudioMode)
            QMonocleAudioHandle(lMonoclePersistence ? "persistent" : "active", lMonocleFlag ? "true" : "false");
        else QMonocleTabRun(lMonocleTab => lMonoclePersistence
            ? lMonocleRegimen.LRegimenSectionPersist(lMonocleTab, _qMonocleFileList, _qMonocleSection, lMonocleFlag)
            : lMonocleRegimen.LRegimenSectionEnable(lMonocleTab, _qMonocleFileList, _qMonocleSection, lMonocleFlag));
        OnPropertyChanged(lMonoclePersistence ? nameof(QMonoclePersistence) : nameof(QMonocleActivation));
    }
    private void QMonocleStageReset()
    {
        if (_qMonocleAudioMode) return;
        if (_qMonocleStage == "crop") QMonocleCropSelect("reset", "0");
        else if (_qMonocleStage == "whitebalance") _qMonocleBalance.QMonocleBalanceReset();
        else if (_qMonocleStage is "curve" or "gamma")
            QMonocleChannelReset(_qMonocleStage == "curve" ? "all" : "gamma");
    }
    internal LRegimenView? QMonocleStageApply(Guid lMonocleTab, string? lMonocleStage, string[] lMonocleFileList,
        bool lMonocleAudioFlag)
    {
        bool lMonocleHideAudio = lMonocleStage is null;
        lMonocleStage ??= lMonocleTab == _qMonocleTab && lMonocleAudioFlag == _qMonocleAudioMode ? _qMonocleStage : "";
        _qMonocleAudioMode = lMonocleAudioFlag;
        if (!lMonocleAudioFlag || lMonocleTab == Guid.Empty)
            return QMonocleEntranceDraw(lMonocleTab, lMonocleStage, lMonocleFileList);
        QMonocleTabClear(); QMonoclePanelsHide(lMonocleHideAudio);
        (_qMonocleTab, _qMonocleStage, _qMonocleFileList) = (lMonocleTab, lMonocleStage, lMonocleFileList);
        if (lMonocleStage.Length == 0) QMonocleVacancySet(false, false); else QMonocleAudioShow();
        return null;
    }
    private LRegimenView? QMonocleEntranceDraw(Guid lMonocleTab, string lMonocleStage, string[] lMonocleFileList,
        string? lMonocleMessage = null, LRegimenView? lMonocleSheet = null)
    {
        if (_qMonocleClosure || !_qMonocleOpenFlag) return null;
        if (lMonocleTab != Guid.Empty) lMonocleSheet ??= lMonocleRegimen.LRegimenEntranceRead(lMonocleTab);
        bool lMonocleParity = lMonocleTab != Guid.Empty && lMonocleTab == _qMonocleTab
            && lMonocleStage == _qMonocleStage && lMonocleSheet?.LRegimenPath == _qMonocleSource;
        if (!lMonocleParity) { QMonocleTabClear(); QMonoclePanelsHide(true); }
        (_qMonocleSource, _qMonocleFileList, _qMonocleTab, _qMonocleStage) =
            (lMonocleSheet?.LRegimenPath ?? string.Empty, lMonocleFileList, lMonocleTab, lMonocleStage);
        QMonocleStageDraw(lMonocleStage, lMonocleSheet, lMonocleMessage);
        return lMonocleSheet;
    }
    internal void QMonocleEditDraw(Guid lMonocleTab, LRegimenView lMonocleSheet)
    {
        if (lMonocleTab == _qMonocleTab && !_qMonocleAudioMode)
            QMonocleEntranceDraw(lMonocleTab, _qMonocleStage, _qMonocleFileList, null, lMonocleSheet);
    }
    private void QMonocleStageDraw(string lMonocleStage, LRegimenView? lMonocleSheet, string? lMonocleMessage = null)
    {
        string? lMonocleKey = null; bool lMonoclePresence = true;
        bool lMonoclePreview = lMonocleTurntable?.LTurntableEntranceState.LTurntableStateCapability ?? true;
        if (_qMonocleTab == Guid.Empty || lMonocleSheet is null) lMonoclePresence = false;
        else if (lMonocleStage == "crop") _qMonocleCrop.QMonocleCropShow(lMonocleSheet);
        else if (lMonocleStage == "whitebalance")
        {
            var lMonocleBalance = lMonocleSheet.LRegimenBalance;
            _qMonocleBalance.QMonocleBalanceShow(lMonocleSheet, lMonoclePreview);
            qMonocleRosette.QRosetteEntranceShow(lMonocleBalance.LRegimenSamplePresence
                ? qMonocleRosette.QRosetteEntrancePlace(lMonocleBalance.LRegimenSampleRed,
                    lMonocleBalance.LRegimenSampleGreen, lMonocleBalance.LRegimenSampleBlue) : null);
        }
        else if (lMonocleStage == "curve") lMonocleKey = _qMonocleCurve.QMonocleCurveShow(lMonocleSheet);
        else lMonoclePresence = _qMonocleTone.QMonocleToneShow(
            lMonocleStage, lMonocleSheet, lMonoclePreview, lMonocleFlyleaf, out lMonocleKey);
        if (lMonocleMessage is not null) QMonocleVacancySet(false, true, lMonocleMessage);
        else QMonocleVacancySet(lMonoclePresence && lMonocleKey is null, lMonoclePresence,
            lMonocleKey is null ? null : QMonoclePhraseRead(lMonocleKey));
    }
    private void QMonocleAudioShow(string? lMonocleMessage = null)
    {
        var lMonocleView = lMonocleItinerary.LItineraryStageRead(_qMonocleTab, _qMonocleStage);
        if (lMonocleView.LItineraryStanding != 0) { QMonoclePanel = string.Empty; _qMonocleAudio.QMonocleAudioHide(); }
        bool lMonoclePresence = lMonocleView.LItineraryStanding == 0 && _qMonocleAudio.QMonocleAudioShow(
            _qMonocleStage, (lMonocleView.LItineraryFlag & 1) != 0, (lMonocleView.LItineraryFlag & 2) != 0,
            (lMonocleView.LItineraryFlag & 4) != 0, lMonocleView.LItineraryValueList);
        QMonocleVacancySet(lMonoclePresence && lMonocleMessage is null, lMonoclePresence, lMonocleMessage);
    }
    private void QMonocleTabClear()
    {
        if (_qMonocleTab == Guid.Empty) return;
        _qMonocleGesture.QMonocleGestureCancel(); (_qMonocleTab, _qMonocleStage) = (Guid.Empty, string.Empty);
    }
    private void QMonoclePanelsHide(bool lMonocleAudioFlag)
    {
        QMonoclePanel = string.Empty; _qMonocleCurve.QMonocleCurveHide();
        if (lMonocleAudioFlag) _qMonocleAudio.QMonocleAudioHide();
        _qMonocleCrop.QMonocleCropHide(); _qMonocleTone.QMonocleToneHide();
    }
    private void QMonocleVacancySet(bool lMonoclePresence, bool lMonocleFooterFlag, string? lMonocleMessage = null)
    {
        QMonocleTitle = QMonoclePhraseRead(
            QMonocleSound.QMonocleTitleRead(_qMonocleTab == Guid.Empty ? "" : _qMonocleStage));
        (QMonocleVacancyPresence, QMonocleFooterPresence) = (!lMonoclePresence, lMonocleFooterFlag);
        if (!lMonoclePresence) QMonocleVacancy = lMonocleMessage ?? QMonoclePhraseRead("Inspector.Empty.Notice");
    }
    internal void QMonocleCurvePlace(double lMonocleInput, double lMonocleOutput) => QMonocleTabRun(lMonocleTab =>
    {
        var lMonocleReply = QMonocleCurveSend(lMonocleTab, 1, 0, Guid.NewGuid(), lMonocleInput, lMonocleOutput);
        if (lMonocleReply.LRegimenMarkerPresence) _qMonocleCurve.QMonoclePointSet(lMonocleReply.LRegimenPointMarker);
        return lMonocleReply;
    });
    internal void QMonocleCurveMove(Guid lMonoclePoint, double lMonocleInput, double lMonocleOutput) => QMonocleTabRun(
        lMonocleTab => QMonocleCurveSend(lMonocleTab, 2, 0, lMonoclePoint, lMonocleInput, lMonocleOutput));
    internal void QMonocleCurveUpdate(Guid lMonoclePoint, string lMonocleInput, string lMonocleOutput)
    {
        bool lMonocleFlag = QMonocleRule.QMonocleNumberRead(lMonocleInput.TrimEnd('%'), out double lMonocleAbscissa);
        if (lMonocleFlag && QMonocleRule.QMonocleNumberRead(lMonocleOutput.TrimEnd('%'), out double lMonocleOrdinate))
            QMonocleCurveMove(lMonoclePoint, lMonocleAbscissa / 100, lMonocleOrdinate / 100);
        else QMonocleEntranceDraw(_qMonocleTab, _qMonocleStage, _qMonocleFileList, string.Format(
            QMonoclePhraseRead("Options.Refusal.Number"), lMonocleFlag ? lMonocleOutput : lMonocleInput));
    }
    internal void QMonocleAudioHandle(string lMonocleField, string lMonocleValue)
    {
        bool lMonocleRevision = false;
        var lMonocleFields = QMonocleRule.QMonocleFieldRead(_qMonocleStage, lMonocleField, lMonocleValue);
        int lMonocleCount = 0; byte lMonocleResult = 7;
        foreach (var (lMonocleSlot, lMonocleEntry) in lMonocleFields)
        {
            lMonocleResult = lMonocleItinerary.LItineraryStageUpdate(
                _qMonocleTab, _qMonocleStage, lMonocleSlot, lMonocleEntry, _qMonocleFileList);
            lMonocleRevision |= lMonocleResult is 0 or 8;
            ++lMonocleCount;
            if (lMonocleResult is not (0 or 7)) break;
        }
        QMonocleAudioShow(QMonocleRule.QMonocleAudioRead(
            lMonocleResult, lMonocleRevision, lMonocleCount < lMonocleFields.Length, QMonoclePhraseRead));
        if (lMonocleRevision) QMonoclePreviewAlteration?.Invoke(_qMonocleTab, false);
    }
    internal void QMonocleFlagSet(string lMonocleFlag, bool lMonocleValue) => QMonocleTabRun(lMonocleTab =>
        lMonocleRegimen.LRegimenFlagChange(
            lMonocleTab, _qMonocleFileList, QMonocleRule.QMonocleFlagRead(lMonocleFlag), lMonocleValue));
    internal void QMonocleRatioSet(string lMonocleWidth, string lMonocleHeight) => QMonocleTabRun(lMonocleTab =>
        lMonocleRegimen.LRegimenRatioParse(lMonocleTab, _qMonocleFileList, lMonocleWidth, lMonocleHeight));
    internal void QMonocleBalanceSelect(string lMonocleOption) => QMonocleTabRun(lMonocleTab =>
        lMonocleRegimen.LRegimenBalanceApply(
            lMonocleTab, _qMonocleFileList, 0, QMonocleRule.QMonocleCodeRead(lMonocleOption), 0));
    internal void QMonocleCurveSelect(string lMonocleOption) => QMonocleTabRun(lMonocleTab =>
        QMonocleCurveSend(lMonocleTab, 0, QMonocleRule.QMonocleCodeRead(lMonocleOption), Guid.Empty, 0, 0));
    internal void QMonocleCurveRemove(Guid lMonoclePoint) =>
        QMonocleTabRun(lMonocleTab => QMonocleCurveSend(lMonocleTab, 3, 0, lMonoclePoint, 0, 0));
    private LRegimenReply QMonocleCurveSend(Guid lMonocleTab, uint lMonocleAction, uint lMonocleChannel,
        Guid lMonoclePoint, double lMonocleInput, double lMonocleOutput) =>
        lMonocleRegimen.LRegimenCurveApply(lMonocleTab, _qMonocleFileList, lMonocleAction, lMonocleChannel,
            lMonoclePoint != Guid.Empty, lMonoclePoint, lMonocleInput, lMonocleOutput);
    internal void QMonocleCropSelect(string lMonocleList, string lMonocleOption)
    {
        if (lMonocleList != "drawing") QMonocleTabRun(lMonocleTab => lMonocleRegimen.LRegimenOptionSelect(
            lMonocleTab, _qMonocleFileList, lMonocleList == "reset" ? 3u : 2u,
            QMonocleRule.QMonocleCodeRead(lMonocleOption), 0));
        else if (lMonocleOption != "1") _qMonocleGesture.QMonocleGestureCancel();
        else if (!_qMonocleGesture.QMonocleGestureDraw(lMonocleRegimen.LRegimenEntranceRead(_qMonocleTab), 0))
            _qMonocleCrop.QMonocleDrawingCancel();
    }
    internal void QMonocleSlotSet(string lMonocleSlot, double lMonocleValue) => QMonocleTabRun(lMonocleTab =>
        lMonocleSlot == "balance"
            ? lMonocleRegimen.LRegimenBalanceApply(lMonocleTab, _qMonocleFileList, 1, 0, lMonocleValue)
            : lMonocleRegimen.LRegimenColorApply(
                lMonocleTab, _qMonocleFileList, QMonocleRule.QMonocleCodeRead(lMonocleSlot), lMonocleValue));
    internal void QMonocleSlotUpdate(string lMonocleSlot, string lMonocleValue)
    {
        if (_qMonocleStage == "crop") QMonocleTabRun(lMonocleTab => lMonocleRegimen.LRegimenInsetUpdate(
            lMonocleTab, _qMonocleFileList, QMonocleRule.QMonocleInsetRead(lMonocleSlot), lMonocleValue));
        else if (QMonocleRule.QMonocleNumberRead(lMonocleValue, out double lMonocleNumber))
            QMonocleSlotSet(lMonocleSlot, lMonocleNumber);
        else QMonocleEntranceDraw(_qMonocleTab, _qMonocleStage, _qMonocleFileList,
            string.Format(QMonoclePhraseRead("Options.Refusal.Number"), lMonocleValue));
    }
    internal void QMonocleChannelReset(string lMonocleChannel) => QMonocleTabRun(lMonocleTab => lMonocleChannel switch
    {
        "balance" => lMonocleRegimen.LRegimenBalanceApply(lMonocleTab, _qMonocleFileList, 2, 0, 0),
        "gamma" => lMonocleRegimen.LRegimenColorApply(lMonocleTab, _qMonocleFileList, 9, 0),
        _ => QMonocleCurveSend(lMonocleTab, lMonocleChannel == "channel" ? 4u : 5u, 0, Guid.Empty, 0, 0),
    });
    private void QMonocleTabRun(Func<Guid, LRegimenReply> lMonocleAction, bool lMonoclePick = false)
    {
        if (_qMonocleTab == Guid.Empty || _qMonocleClosure) return;
        var lMonocleReply = lMonocleAction(_qMonocleTab);
        var lMonocleMessage = QMonocleRule.QMonocleMessageRead(
            lMonocleReply, lMonoclePick, _qMonocleStage, QMonoclePhraseRead);
        if (lMonocleReply.LRegimenVerdict is LRegimenVerdict.LRegimenRevision or LRegimenVerdict.LRegimenPropagation
            && QMonoclePreviewAlteration is { } lMonocleRevision)
        {
            var lMonocleTarget = (_qMonocleTab, _qMonocleStage, _qMonocleSource);
            lMonocleRevision(_qMonocleTab, true);
            if (lMonocleMessage != null && lMonocleTarget == (_qMonocleTab, _qMonocleStage, _qMonocleSource))
                QMonocleVacancySet(false, true, lMonocleMessage);
        }
        else QMonocleEntranceDraw(_qMonocleTab, _qMonocleStage, _qMonocleFileList, lMonocleMessage);
    }
    internal void QMonocleCropHandle(int lMonocleAbscissa, int lMonocleOrdinate, int lMonocleWidth, int lMonocleHeight)
        => QMonocleTabRun(lMonocleTab => lMonocleRegimen.LRegimenCropDraw(lMonocleTab, _qMonocleFileList,
            lMonocleAbscissa, lMonocleOrdinate, lMonocleWidth, lMonocleHeight, 0, 0, 0));
    internal void QMonocleSampleHandle(uint lMonocleReference, double lMonocleAbscissa, double lMonocleOrdinate)
    {
        var lMonocleSample = lMonocleRegimen.LRegimenSampleRead(
            _qMonocleSource, QMonocleCursorRead(), lMonocleAbscissa, lMonocleOrdinate, 3);
        if (lMonocleSample.LRegimenStatus == LRegimenSampleStatus.LRegimenSampleValue)
            QMonocleTabRun(lMonocleTab => lMonocleRegimen.LRegimenBalanceApply(lMonocleTab, _qMonocleFileList,
                lMonocleReference, QMonocleRule.QMonocleSampleBuild(
                    lMonocleSample.LRegimenRed, lMonocleSample.LRegimenGreen, lMonocleSample.LRegimenBlue), 0), true);
        else _qMonocleBalance.QMonocleFailureShow();
    }
    private void QMonocleWheelHandle(QRosettePoint lMonoclePoint)
    {
        if (qMonocleRosette.QRosetteEntranceResolve(lMonoclePoint) is { } lMonocleSample) QMonocleTabRun(
            lMonocleTab => lMonocleRegimen.LRegimenBalanceApply(
                lMonocleTab, _qMonocleFileList, 3, lMonocleSample, 0), true);
    }
    private double QMonocleCursorRead() =>
        lMonocleTurntable?.LTurntableEntranceRead(LTurntableSlot.LTurntableSlotStage)?.LTurntableReadingPosition
            .TotalSeconds is double lMonocleCursor && double.IsFinite(lMonocleCursor) && lMonocleCursor >= 0
            ? lMonocleCursor : 0;
    internal void QMonocleHistogramDefer()
    {
        if (_qMonocleContext is not null) _qMonocleContext.Post(_ => QMonocleHistogramStart(), null);
        else QMonocleHistogramStart();
    }
    private void QMonocleHistogramStart()
    {
        if (_qMonocleClosure) return; QMonocleHistogramClear(); _qMonocleTimer = lMonocleClock.LClockEntranceStart(
            new LClockSpan(TimeSpan.FromMilliseconds(220)), () => { _qMonocleTimer = null; QMonocleHistogramRead(); });
    }
    internal void QMonocleHistogramClear() { _qMonocleTimer?.Invoke(); _qMonocleTimer = null; }
    private void QMonocleHistogramRead()
    {
        if (_qMonocleClosure || _qMonocleStage != "curve" || _qMonocleSource.Length == 0) return;
        double lMonocleCursor = QMonocleCursorRead();
        if (!_qMonocleCurve.QMonocleHistogramMatch(_qMonocleSource, lMonocleCursor))
            _qMonocleCurve.QMonocleHistogramSet(_qMonocleSource, lMonocleCursor,
                lMonocleRegimen.LRegimenHistogramRead(_qMonocleSource, lMonocleCursor));
    }
    private void QMonocleTurnHandle(LTurntableAlteration lMonocleAlteration)
    {
        if (!_qMonocleClosure && _qMonocleStage == "curve" && _qMonocleSource.Length != 0
            && lMonocleAlteration.LTurntableAlterationSlot == LTurntableSlot.LTurntableSlotStage)
            QMonocleHistogramDefer();
    }
    private string QMonoclePhraseRead(string lMonocleKey) => lMonoclePhrase?.Invoke(lMonocleKey) ?? lMonocleKey;
}

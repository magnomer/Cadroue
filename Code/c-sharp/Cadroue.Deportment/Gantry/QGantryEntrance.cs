using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QGantryEntrance : ObservableObject
{
    private const double QGantryFadeOpacity = 0.72;

    private readonly QDeckingEntrance _qDeckingHost;
    private readonly Action<LQuireTitle[]> _qGantryOrderAction;
    private readonly Func<bool>? _qGantryBusyGuard;
    private readonly LQuireEntrance _qGantryReader;
    private readonly QMissiveEntrance _qGantryMissive;
    private readonly LRiggingEntrance _lGantryRigging;
    private readonly Func<string, string> _qGantryPhrase;
    private readonly QGantryState _qGantryState = new();
    private readonly QGantryDrag _qGantryDrag = new();
    private bool _qGantryOpenFlag;
    private Guid? _qGantryEditTab;
    private Action? _qGantryRestoreAction;
    private Func<bool>? _qGantryHoverAction;
    private (QGantryTab Row, double GrabAbscissa, double GrabOrdinate,
        double Width, double Height, Action BringAction, Action FocusAction)? _qGantryPendingPress;
    private bool _qGantryRestoreFlag;

    [ObservableProperty] private bool _qGantryRail = true;
    [ObservableProperty] private bool _qGantryTrayState;
    [ObservableProperty] private string _qGantryAddLabel = string.Empty;
    [ObservableProperty] private string _qGantryRenameLabel = string.Empty;
    [ObservableProperty] private bool _qGantryGhostState;
    [ObservableProperty] private double _qGantryGhostAbscissa, _qGantryGhostOrdinate;
    [ObservableProperty] private double _qGantryGhostWidth, _qGantryGhostHeight;
    [ObservableProperty] private string _qGantryGhostCaption = string.Empty, _qGantryGhostIcon = string.Empty;

    private QGantryEntrance(
        LQuireEntrance qGantryReader, QMissiveEntrance qGantryMissive, LRiggingEntrance lGantryRigging,
        Func<string, string> qGantryPhrase, QDeckingEntrance qDeckingHost, Action<LQuireTitle[]> qGantryOrderAction,
        Func<bool>? qGantryBusyGuard)
    {
        (_qGantryOrderAction, _qGantryBusyGuard) = (qGantryOrderAction, qGantryBusyGuard);
        (_qGantryReader, _qGantryMissive, _lGantryRigging, _qGantryPhrase, _qDeckingHost) =
            (qGantryReader, qGantryMissive, lGantryRigging, qGantryPhrase, qDeckingHost);
        QGantryTrayAction = new RelayCommand(QGantryTrayOpen);
        QGantryAddAction = new RelayCommand<QGantryOption>(QGantryAddRun);
        QGantrySelectAction = new RelayCommand<Guid>(QGantrySelectRun, QGantryEditCheck);
        QGantryCloseAction = new RelayCommand<Guid>(QGantryCloseRun);
        QGantryRemoveAction = new RelayCommand<Guid>(QGantryRemoveRun, QGantryEditCheck);
        QGantryRenameAction = new RelayCommand<Guid>(QGantryRenameRun, QGantryEditCheck);
        QGantryCommitAction = new RelayCommand(() => QGantryNameCommit(true));
        QGantryCancelAction = new RelayCommand(() => QGantryNameCancel(true));
    }

    public bool QGantryEditState => _qGantryEditTab is not null;
    public ObservableCollection<QGantryTab> QGantryTabList => _qGantryState.QGantryTabList;
    public ObservableCollection<QGantryOption> QGantryOptionList { get; } = [];
    public IRelayCommand QGantryTrayAction { get; }
    public IRelayCommand<QGantryOption> QGantryAddAction { get; }
    public IRelayCommand<Guid> QGantrySelectAction { get; }
    public IRelayCommand<Guid> QGantryCloseAction { get; }
    public IRelayCommand<Guid> QGantryRemoveAction { get; }
    public IRelayCommand<Guid> QGantryRenameAction { get; }
    public IRelayCommand QGantryCommitAction { get; }
    public IRelayCommand QGantryCancelAction { get; }

    public static QGantryEntrance QGantryEntranceCreate(
        LQuireEntrance qGantryReader, QMissiveEntrance qGantryMissive, LRiggingEntrance lGantryRigging,
        Func<string, string> qGantryPhrase, QDeckingEntrance qDeckingHost, Action<LQuireTitle[]> qGantryOrderAction,
        Func<bool>? qGantryBusyGuard = null) =>
        new(qGantryReader, qGantryMissive, lGantryRigging,
            qGantryPhrase, qDeckingHost, qGantryOrderAction, qGantryBusyGuard);

    public void QGantryEntranceOpen()
    {
        if (_qGantryOpenFlag) { return; }
        _qGantryOpenFlag = true;
        QGantryAddLabel = _qGantryPhrase("Tab.Add");
        QGantryRenameLabel = _qGantryPhrase("Tab.Rename.Name");
        QGantryOptionLoad();
        _qDeckingHost.QDeckingAlteration += QGantryAlterationApply;
    }

    public void QGantryEntranceClose()
    {
        if (!_qGantryOpenFlag) { return; }
        _qGantryOpenFlag = false;
        _qDeckingHost.QDeckingAlteration -= QGantryAlterationApply;
        QGantryActionCancel();
        QGantryTrayState = false;
        _qGantryState.QGantryStateClear();
        QGantryOptionList.Clear();
        (_qGantryRestoreAction, _qGantryHoverAction, _qGantryPendingPress, _qGantryRestoreFlag) =
            (null, null, null, false);
    }

    public void QGantryOrientationSet(bool qGantryRail)
    {
        if (qGantryRail == QGantryRail) { return; }
        QGantryActionCancel();
        QGantryRail = qGantryRail;
        _qGantryState.QGantryHoverSet(null);
    }

    public static void QGantryHoverSet(object? qGantryContext, object? qGantryTab)
    {
        if (qGantryContext is QGantryEntrance { _qGantryOpenFlag: true, QGantryGhostState: false } qGantryTarget
            && qGantryTab is QGantryTab qGantryRow)
        { qGantryTarget._qGantryState.QGantryHoverSet(qGantryRow.QGantryTabId); }
    }

    public static void QGantryHoverClear(object? qGantryContext, object? qGantryTab)
    {
        if (qGantryContext is QGantryEntrance { _qGantryOpenFlag: true } qGantryTarget)
        {
            qGantryTarget._qGantryState.QGantryHoverClear((qGantryTab as QGantryTab)?.QGantryTabId);
        }
    }

    public static void QGantryLabelHandle(
        object? qGantryContext, object? qGantryTab, int qGantryCount, Action qGantryHandleAction)
    {
        if (qGantryContext is not QGantryEntrance { _qGantryOpenFlag: true } qGantryTarget
            || qGantryTab is not QGantryTab qGantryRow
            || qGantryCount < 2) { return; }
        qGantryHandleAction();
        qGantryTarget.QGantryDragCancel();
        qGantryTarget.QGantryRenameStart(qGantryRow);
    }

    public static void QGantryPressPrepare(
        object? qGantryContext, object? qGantryTab,
        double qGantryGrabAbscissa, double qGantryGrabOrdinate,
        double qGantryWidth, double qGantryHeight,
        Action qGantryBringAction, Action qGantryFocusAction)
    {
        if (qGantryContext is not QGantryEntrance { _qGantryOpenFlag: true, _qGantryEditTab: null } qGantryTarget
            || qGantryTab is not QGantryTab qGantryRow) { return; }
        qGantryTarget._qGantryPendingPress = (
            qGantryRow, qGantryGrabAbscissa, qGantryGrabOrdinate,
            qGantryWidth, qGantryHeight, qGantryBringAction, qGantryFocusAction);
    }

    public static void QGantryPressHandle(
        object? qGantryContext, int qGantryCount,
        double qGantryOriginAbscissa, double qGantryOriginOrdinate,
        Action qGantryHandleAction, Func<bool> qGantryCaptureAction, Action qGantryReleaseAction)
    {
        if (qGantryContext is not QGantryEntrance qGantryTarget) { return; }
        var qGantryPendingPress = qGantryTarget._qGantryPendingPress;
        qGantryTarget._qGantryPendingPress = null;
        if (!qGantryTarget._qGantryOpenFlag || qGantryTarget._qGantryEditTab is not null
            || qGantryPendingPress is not { } qGantryPress || qGantryCount != 1) { return; }
        qGantryHandleAction();
        qGantryPress.BringAction();
        qGantryPress.FocusAction();
        if (!qGantryTarget.QGantryTabSelect(qGantryPress.Row.QGantryTabId)) { return; }
        qGantryTarget._qGantryDrag.QGantryDragStart(
            qGantryPress.Row, qGantryOriginAbscissa, qGantryOriginOrdinate,
            qGantryPress.GrabAbscissa, qGantryPress.GrabOrdinate, qGantryPress.Width, qGantryPress.Height,
            qGantryCaptureAction, qGantryReleaseAction);
    }

    public static void QGantryDragMove(
        object? qGantryContext, double qGantryPanelAbscissa, double qGantryPanelOrdinate,
        double qGantryHostAbscissa, double qGantryHostOrdinate, string qGantryButton)
    {
        if (qGantryContext is not QGantryEntrance { _qGantryOpenFlag: true } qGantryTarget) { return; }
        bool qGantryPastFlag = qGantryTarget._qGantryDrag.QGantryDragState
            && qGantryTarget._qGantryDrag.QGantryDragCheck(
                qGantryPanelAbscissa, qGantryPanelOrdinate, qGantryTarget._lGantryRigging.LRiggingEntranceRead());
        qGantryTarget._qGantryDrag.QGantryDragMove(
            qGantryHostAbscissa, qGantryHostOrdinate,
            string.Equals(qGantryButton, "Pressed", StringComparison.Ordinal), qGantryPastFlag,
            qGantryTarget.QGantryGhostShow, qGantryTarget.QGantryGhostPlace, qGantryTarget.QGantryDragCancel);
    }

    public static void QGantryDragRelease<GantryItem>(
        object? qGantryContext, double qGantryPanelAbscissa, double qGantryPanelOrdinate,
        Func<int, GantryItem?> qGantryItemReader, Func<GantryItem, (double, double)> qGantryEdgeReader)
        where GantryItem : class
    {
        if (qGantryContext is not QGantryEntrance { _qGantryOpenFlag: true } qGantryTarget) { return; }
        var qGantryEdgeList = qGantryTarget._qGantryDrag.QGantryActiveState
            ? Enumerable.Range(0, qGantryTarget.QGantryTabList.Count).Select(qGantryItemReader)
                .Select(qGantryItem => qGantryItem is null ? ((double, double)?)null : qGantryEdgeReader(qGantryItem))
                .ToArray() : [];
        var (qGantryTab, qGantryTargetIndex) = qGantryTarget._qGantryDrag.QGantryDragRelease(
            qGantryPanelAbscissa, qGantryPanelOrdinate, qGantryEdgeList, qGantryTarget.QGantryRail);
        qGantryTarget.QGantryGhostClear();
        qGantryTarget._qGantryState.QGantryDragApply(null, 1.0);
        qGantryTarget._qGantryState.QGantryHoverSet(null);
        if (qGantryTab is null || qGantryTargetIndex < 0) { return; }
        int qGantrySource = qGantryTarget._qGantryState.QGantryIndexFind(qGantryTab.QGantryTabId);
        if (qGantrySource >= 0 && qGantryTargetIndex != qGantrySource)
        {
            _ = qGantryTarget.QGantryReplyHandle(
                qGantryTarget._qGantryReader.LQuireEntranceMove(qGantryTab.QGantryTabId, qGantryTargetIndex));
        }
    }

    public static void QGantryDragCancel(object? qGantryContext)
    {
        if (qGantryContext is QGantryEntrance qGantryTarget) { qGantryTarget.QGantryDragCancel(); }
    }

    public static void QGantryFocusApply(
        object? qGantryContext, object? qGantryVisibleFlag,
        Action qGantryFocusAction, Action qGantryRestoreAction, Func<bool> qGantryHoverAction)
    {
        if (qGantryContext is not QGantryEntrance qGantryTarget) { return; }
        if (qGantryVisibleFlag is true)
        {
            qGantryTarget._qGantryRestoreAction = qGantryRestoreAction;
            qGantryTarget._qGantryHoverAction = qGantryHoverAction;
            if (SynchronizationContext.Current is { } qGantryThread)
            { qGantryThread.Post(_ => qGantryFocusAction(), null); }
            else { qGantryFocusAction(); }
            return;
        }
        qGantryTarget._qGantryHoverAction = null;
        if (qGantryTarget._qGantryRestoreFlag)
        {
            qGantryTarget._qGantryRestoreFlag = false;
            qGantryTarget._qGantryRestoreAction?.Invoke();
            qGantryTarget._qGantryRestoreAction = null;
        }
    }

    public static void QGantryBlurHandle(object? qGantryContext)
    {
        if (qGantryContext is QGantryEntrance { _qGantryOpenFlag: true, _qGantryEditTab: not null } qGantryTarget)
        { qGantryTarget.QGantryNameCommit(false); }
    }

    public void QGantryOutsideHandle()
    {
        if (_qGantryOpenFlag && _qGantryEditTab is not null
            && !(_qGantryHoverAction?.Invoke() ?? false))
        { QGantryNameCommit(false); }
    }

    private void QGantryDragCancel()
    {
        if (_qGantryDrag.QGantryDragClear())
        {
            QGantryGhostClear();
            _qGantryState.QGantryDragApply(null, 1.0);
            _qGantryState.QGantryHoverSet(null);
        }
    }

    internal static string QGantryTitleRead(LQuireTitle qGantryTab, Func<string, string> qGantryPhrase) =>
        QGantryState.QGantryTitleRead(qGantryTab, qGantryPhrase);

    private void QGantryGhostShow(
        QGantryTab qGantryTab, double qGantryAbscissa, double qGantryOrdinate,
        double qGantryWidth, double qGantryHeight)
    {
        (QGantryGhostCaption, QGantryGhostIcon) = (qGantryTab.QGantryTabCaption, qGantryTab.QGantryTabIcon);
        (QGantryGhostWidth, QGantryGhostHeight) = (qGantryWidth, qGantryHeight);
        QGantryGhostPlace(qGantryAbscissa, qGantryOrdinate);
        QGantryGhostState = true;
        _qGantryState.QGantryHoverSet(null);
        _qGantryState.QGantryDragApply(qGantryTab.QGantryTabId, QGantryFadeOpacity);
    }

    private void QGantryGhostPlace(double qGantryAbscissa, double qGantryOrdinate) =>
        (QGantryGhostAbscissa, QGantryGhostOrdinate) = (qGantryAbscissa, qGantryOrdinate);

    private void QGantryGhostClear() =>
        (QGantryGhostState, QGantryGhostCaption, QGantryGhostIcon) = (false, string.Empty, string.Empty);

    private void QGantryOptionLoad()
    {
        QGantryOptionList.Clear();
        foreach (LQuireKind qGantryKind in Enum.GetValues<LQuireKind>())
        {
            QGantryOptionList.Add(new QGantryOption(
                qGantryKind,
                QGantryState.QGantryCaptionRead(qGantryKind, _qGantryPhrase),
                QGantryState.QGantryFigureRead(qGantryKind)));
        }
    }

    private void QGantryAlterationApply(LQuireTitle[] qGantryList)
    { QGantryNameCancel(); _qGantryState.QGantryTabSync(qGantryList, _qGantryPhrase, _qGantryEditTab); }

    private void QGantryTrayOpen() => QGantryTrayState = true;

    private void QGantryAddRun(QGantryOption qGantryOption) =>
        _ = QGantryReplyHandle(_qGantryReader.LQuireEntranceAdd(qGantryOption.QGantryOptionKind).LQuireVerdict, true);

    private void QGantrySelectRun(Guid qGantryId) { if (_qGantryEditTab is null) { _ = QGantryTabSelect(qGantryId); } }
    private bool QGantryTabSelect(Guid qGantryId) =>
        QGantryReplyHandle(_qGantryReader.LQuireEntranceSelect(qGantryId), true);
    private void QGantryRemoveRun(Guid qGantryId) { if (_qGantryEditTab is null) { QGantryCloseRun(qGantryId); } }

    private void QGantryCloseRun(Guid qGantryId)
    {
        QGantryActionCancel();
        LQuireVerdict qGantryVerdict = _qGantryReader.LQuireEntranceClose(qGantryId, false);
        if (qGantryVerdict == LQuireVerdict.LQuireConfirmation)
        {
            if (!QGantryConfirm()) { return; }
            qGantryVerdict = _qGantryReader.LQuireEntranceClose(qGantryId, true);
        }

        _ = QGantryReplyHandle(qGantryVerdict, true);
    }

    private void QGantryRenameRun(Guid qGantryId)
    {
        if (_qGantryEditTab is not null) { return; }
        int qGantryIndex = _qGantryState.QGantryIndexFind(qGantryId);
        if (QGantryTabList.ElementAtOrDefault(qGantryIndex) is { } qGantryRow) { QGantryRenameStart(qGantryRow); }
    }

    private void QGantryRenameStart(QGantryTab qGantryRow)
    {
        QGantryNameCancel();
        _qGantryEditTab = qGantryRow.QGantryTabId;
        QGantryEditUpdate();
        qGantryRow.QGantryTabDraft = qGantryRow.QGantryTabName;
        qGantryRow.QGantryTabEditing = true;
    }

    private void QGantryNameCommit(bool qGantryFocusFlag)
    {
        if (_qGantryEditTab is not { } qGantryTab) { return; }
        string qGantryInput = QGantryTabList.ElementAtOrDefault(_qGantryState.QGantryIndexFind(qGantryTab))
            ?.QGantryTabDraft ?? string.Empty;
        QGantryNameCancel(qGantryFocusFlag);
        _ = QGantryReplyHandle(_qGantryReader.LQuireNameChange(qGantryTab, qGantryInput), true);
    }

    private void QGantryNameCancel(bool qGantryFocusFlag = false)
    {
        if (_qGantryEditTab is not { } qGantryTab) { return; }
        _qGantryEditTab = null;
        _qGantryRestoreFlag = qGantryFocusFlag;
        QGantryEditUpdate();
        int qGantryIndex = _qGantryState.QGantryIndexFind(qGantryTab);
        if (QGantryTabList.ElementAtOrDefault(qGantryIndex) is { } qGantryRow) { qGantryRow.QGantryTabEditing = false; }
    }

    private bool QGantryEditCheck(Guid qGantryId) => _qGantryEditTab is null;

    private void QGantryEditUpdate()
    {
        QGantrySelectAction.NotifyCanExecuteChanged();
        QGantryRemoveAction.NotifyCanExecuteChanged();
        QGantryRenameAction.NotifyCanExecuteChanged();
    }

    private void QGantryActionCancel() { QGantryNameCancel(); QGantryDragCancel(); }

    private bool QGantryReplyHandle(LQuireVerdict qGantryVerdict, bool qGantrySelection = false)
    {
        if (qGantryVerdict == LQuireVerdict.LQuireAcceptance)
        {
            if (!qGantrySelection)
            {
                LQuireTitle[] qGantryList = _qGantryReader.LQuireTitlesRead();
                _qGantryState.QGantryTabSync(qGantryList, _qGantryPhrase, _qGantryEditTab);
                _qGantryOrderAction(qGantryList);
            }
            return true;
        }

        if (qGantryVerdict == LQuireVerdict.LQuireStasis) { return true; }
        if (_qGantryOpenFlag)
        {
            string qGantryTitle = _qGantryPhrase("Program.Window.Title");
            string qGantryMessage = _qGantryPhrase(qGantryVerdict switch
            {
                LQuireVerdict.LQuireReasonAbsence => "Tab.Refusal.Absence",
                LQuireVerdict.LQuireReasonKind => "Tab.Refusal.Kind",
                LQuireVerdict.LQuireReasonUnavailability => "Tab.Refusal.Unavailability",
                _ => "Tab.Fault.Unknown",
            });
            _ = _qGantryMissive.QMissiveEntranceShow(
                string.IsNullOrWhiteSpace(qGantryTitle) ? "Cadroue" : qGantryTitle, qGantryMessage);
        }

        return false;
    }

    public bool QGantryCloseConfirm() => _qGantryBusyGuard?.Invoke() != true || QGantryConfirm(true);
    private bool QGantryConfirm(bool qGantryAllFlag = false) =>
        _qGantryOpenFlag && _qGantryMissive.QMissiveEntranceConfirm(
            _qGantryPhrase("Tab.Close.BusyTitle"),
            _qGantryPhrase(qGantryAllFlag ? "Tab.Close.BusyAllMessage" : "Tab.Close.BusyMessage"),
            _qGantryPhrase(qGantryAllFlag ? "Terms.Stop" : "Terms.Close"),
            _qGantryPhrase("Terms.Cancel"));
}

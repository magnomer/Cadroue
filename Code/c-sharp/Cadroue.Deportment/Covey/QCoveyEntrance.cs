using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QCoveyEntrance : ObservableObject
{
    private readonly Func<string, string> _qCoveyGlossary;
    private readonly LRiggingEntrance _qCoveyRigging;
    private readonly Cadroue.Reception.LCoveyEntrance _qCoveyRoute;
    private readonly QCoveyFilePort? _qCoveyFilePort;
    private bool _qCoveyOpenFlag;
    private Guid _qCoveyTab;
    private QCoveyCard? _qCoveyEditorCard;
    private Action? _qCoveyRestoreAction;
    private QCoveyRow? _qCoveyPendingRow;
    private QCoveyDragState _qCoveyDragState;

    [ObservableProperty] private QCoveyCaption _qCoveyCaption = new();
    [ObservableProperty] private string _qCoveyTitleLabel = string.Empty;
    [ObservableProperty] private string _qCoveyNoticeLabel = string.Empty;
    [ObservableProperty] private bool _qCoveyCollapseState;
    [ObservableProperty] private bool _qCoveyActionState;
    [ObservableProperty] private bool _qCoveyAutoState;
    [ObservableProperty] private bool _qCoveyStrictState = true;
    [ObservableProperty] private bool _qCoveyFirstState;

    public bool QCoveyManualState => !QCoveyAutoState;
    public bool QCoveyLooseState => !QCoveyStrictState;
    public bool QCoveyRemoveState => !QCoveyFirstState;

    public event Action<bool>? QCoveyCollapseAlteration;
    public event Action<string>? QCoveySelectionAlteration;

    private QCoveyEntrance(
        Func<string, string> lCoveyGlossary, LRiggingEntrance lCoveyRigging,
        Cadroue.Reception.LCoveyEntrance lCoveyRoute, QCoveyFilePort? lCoveyFilePort)
    {
        (_qCoveyGlossary, _qCoveyRigging, _qCoveyRoute, _qCoveyFilePort) =
            (lCoveyGlossary, lCoveyRigging, lCoveyRoute, lCoveyFilePort);
        QCoveyMinimizeAction = new RelayCommand(() =>
        {
            QCoveyCollapseSet(true);
            QCoveyCollapseAlteration?.Invoke(true);
        });
        QCoveyMaximizeAction = new RelayCommand(() =>
        {
            QCoveyCollapseSet(false);
            QCoveyCollapseAlteration?.Invoke(false);
        });
        QCoveyManualAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyModeSet(lCoveyTab, LCoveyMode.LCoveyModeManual)));
        QCoveyAutoAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyModeSet(lCoveyTab, LCoveyMode.LCoveyModeAuto)));
        QCoveyStrictAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyCriterionSet(lCoveyTab, LCoveyMatchMode.LCoveyStrictMode)));
        QCoveyLooseAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyCriterionSet(lCoveyTab, LCoveyMatchMode.LCoveyLooseMode)));
        QCoveyFirstAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyNamingSet(lCoveyTab, LCoveyNaming.LCoveyFirstNaming)));
        QCoveyBaseAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyNamingSet(lCoveyTab, LCoveyNaming.LCoveyNamingBase)));
        QCoveyResolveAction = new RelayCommand<string>(QCoveyResolveRun);
        QCoveySortAction = new RelayCommand(() =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyGroupSort(lCoveyTab)));
        QCoveyRenameAction = new RelayCommand<Guid>(QCoveyEditorStart);
        QCoveyCommitAction = new RelayCommand(() => QCoveyEditorCommit(true));
        QCoveyCancelAction = new RelayCommand(() => QCoveyEditorCancel(true));
        QCoveyDeleteAction = new RelayCommand<Guid>(lCoveyGroup =>
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyGroupDelete(lCoveyTab, lCoveyGroup)));
        QCoveyRemoveAction = new RelayCommand<QCoveyRow>(QCoveyPathRemove);
    }

    public ObservableCollection<QCoveyCard> QCoveyCardList { get; } = [];
    public IRelayCommand QCoveyMinimizeAction { get; }
    public IRelayCommand QCoveyMaximizeAction { get; }
    public IRelayCommand QCoveyManualAction { get; }
    public IRelayCommand QCoveyAutoAction { get; }
    public IRelayCommand QCoveyStrictAction { get; }
    public IRelayCommand QCoveyLooseAction { get; }
    public IRelayCommand QCoveyFirstAction { get; }
    public IRelayCommand QCoveyBaseAction { get; }
    public IRelayCommand<string> QCoveyResolveAction { get; }
    public IRelayCommand QCoveySortAction { get; }
    public IRelayCommand<Guid> QCoveyRenameAction { get; }
    public IRelayCommand QCoveyCommitAction { get; }
    public IRelayCommand QCoveyCancelAction { get; }
    public IRelayCommand<Guid> QCoveyDeleteAction { get; }
    public IRelayCommand<QCoveyRow> QCoveyRemoveAction { get; }

    public static QCoveyEntrance QCoveyEntranceCreate(
        Func<string, string> lCoveyGlossary, LRiggingEntrance lCoveyRigging,
        Cadroue.Reception.LCoveyEntrance lCoveyRoute, QCoveyFilePort? lCoveyFilePort = null) =>
        new(lCoveyGlossary, lCoveyRigging, lCoveyRoute, lCoveyFilePort);

    public void QCoveyEntranceOpen()
    {
        if (_qCoveyOpenFlag) { return; }
        _qCoveyOpenFlag = true;
        QCoveyCaption = QCoveyCourse.QCoveyCaptionBuild(_qCoveyGlossary);
        QCoveyViewDraw();
    }

    public void QCoveyEntranceClose()
    {
        if (!_qCoveyOpenFlag) { return; }
        _qCoveyOpenFlag = false;
        QCoveyEditorCancel(false);
        QCoveyDragRelease(this);
        _qCoveyTab = Guid.Empty;
        QCoveyCardList.Clear();
        QCoveyActionState = false;
        QCoveyNoticeLabel = string.Empty;
    }

    public void QCoveyEntranceShow(Guid lCoveyTab)
    {
        if (lCoveyTab != _qCoveyTab)
        {
            QCoveyEditorCancel(false);
            QCoveyDragRelease(this);
            _qCoveyTab = lCoveyTab;
        }
        if (!_qCoveyOpenFlag) { return; }
        QCoveyViewDraw();
    }

    public void QCoveyEntranceUpdate(Guid lCoveyTab)
    {
        if (_qCoveyOpenFlag && _qCoveyTab != Guid.Empty && _qCoveyTab == lCoveyTab)
        { _ = QCoveyEditApply(_qCoveyRoute.LCoveyTabSync(_qCoveyTab)); }
    }

    public void QCoveyCollapseSet(bool lCoveyMinimization)
    {
        if (lCoveyMinimization) { QCoveyEditorCancel(false); QCoveyDragRelease(this); }
        QCoveyCollapseState = lCoveyMinimization;
    }

    public static void QCoveyNameHandle(
        object? lCoveyContext, object? lCoveyCardContext, int lCoveyCount, Action lCoveyHandleAction)
    {
        if (lCoveyContext is not QCoveyEntrance { _qCoveyOpenFlag: true } lCoveyTarget
            || lCoveyCardContext is not QCoveyCard lCoveyCard || lCoveyCount != 2) { return; }
        lCoveyHandleAction();
        lCoveyTarget.QCoveyEditorStart(lCoveyCard.QCoveyCardId);
    }

    public static void QCoveyFocusApply(
        object? lCoveyContext, object? lCoveyVisibility, Action lCoveyFocusAction, Action lCoveyRestoreAction)
    {
        if (lCoveyContext is QCoveyEntrance { _qCoveyOpenFlag: true } lCoveyTarget && lCoveyVisibility is true)
        { lCoveyTarget._qCoveyRestoreAction = lCoveyRestoreAction; lCoveyFocusAction(); }
    }

    public static void QCoveyBlurHandle(object? lCoveyContext, bool lCoveyFocusFlag)
    {
        if (lCoveyContext is QCoveyEntrance { _qCoveyOpenFlag: true, _qCoveyEditorCard: not null } lCoveyTarget
            && !lCoveyFocusFlag)
        { lCoveyTarget.QCoveyEditorCommit(false); }
    }

    public static void QCoveyPressPrepare(object? lCoveyContext, object? lCoveyRowContext)
    {
        if (lCoveyContext is QCoveyEntrance { _qCoveyOpenFlag: true } lCoveyTarget
            && lCoveyRowContext is QCoveyRow lCoveyRow)
        { lCoveyTarget._qCoveyPendingRow = lCoveyRow; }
    }

    public static void QCoveyDragStart(object? lCoveyContext, double lCoveyAbscissa, double lCoveyOrdinate)
    {
        if (lCoveyContext is not QCoveyEntrance lCoveyTarget) { return; }
        QCoveyRow? lCoveyPendingRow = lCoveyTarget._qCoveyPendingRow;
        lCoveyTarget._qCoveyPendingRow = null;
        if (lCoveyTarget._qCoveyOpenFlag && lCoveyPendingRow is not null)
        {
            lCoveyTarget._qCoveyDragState = new(lCoveyAbscissa, lCoveyOrdinate, lCoveyPendingRow);
            lCoveyTarget.QCoveySelectionAlteration?.Invoke(lCoveyPendingRow.QCoveyRowPath);
            return;
        }
        lCoveyTarget._qCoveyDragState = default;
    }

    public static void QCoveyDragMove(
        object? lCoveyContext, double lCoveyAbscissa, double lCoveyOrdinate, string lCoveyButton,
        Action<object> lCoveyStartAction)
    {
        if (lCoveyContext is not QCoveyEntrance { _qCoveyOpenFlag: true } lCoveyTarget
            || lCoveyTarget._qCoveyDragState.QCoveyDragRow is not { } lCoveyRow) { return; }
        if (!string.Equals(lCoveyButton, "Pressed", StringComparison.Ordinal))
        { lCoveyTarget._qCoveyDragState = default; return; }
        if (lCoveyTarget._qCoveyDragState.QCoveyDragAbscissa is not { } lCoveyOriginAbscissa
            || lCoveyTarget._qCoveyDragState.QCoveyDragOrdinate is not { } lCoveyOriginOrdinate
            || !QCoveyDragCheck(
                lCoveyAbscissa, lCoveyOrdinate, lCoveyOriginAbscissa, lCoveyOriginOrdinate,
                lCoveyTarget._qCoveyRigging.LRiggingEntranceRead()))
        { return; }

        lCoveyTarget._qCoveyDragState = default;
        lCoveyStartAction(new QCoveyTransfer(lCoveyRow.QCoveyRowGroup, lCoveyRow.QCoveyRowPath));
    }

    public static void QCoveyDragRelease(object? lCoveyContext)
    {
        if (lCoveyContext is QCoveyEntrance lCoveyTarget)
        { lCoveyTarget._qCoveyDragState = default; lCoveyTarget._qCoveyPendingRow = null; }
    }

    private static bool QCoveyDragCheck(
        double lCoveyAbscissa, double lCoveyOrdinate, double lCoveyOriginAbscissa, double lCoveyOriginOrdinate,
        LRiggingReach lCoveyReach) =>
        Math.Abs(lCoveyAbscissa - lCoveyOriginAbscissa) >= lCoveyReach.LRiggingReachWidth
        || Math.Abs(lCoveyOrdinate - lCoveyOriginOrdinate) >= lCoveyReach.LRiggingReachHeight;

    public static void QCoveyDropRun(
        object? lCoveyContext, object? lCoveyTargetContext, object? lCoveyTransfer, object? lCoveyRows,
        object? lCoveyFiles, string lCoveyEffects, bool lCoveyHandleFlag, bool lCoveyDropFlag,
        Action lCoveyCopyAction, Action lCoveyMoveAction, Action lCoveyRejectAction) =>
        QCoveyDropRun<object>(
            lCoveyContext, lCoveyTargetContext, lCoveyTransfer, lCoveyRows, lCoveyFiles, lCoveyEffects,
            lCoveyHandleFlag, lCoveyDropFlag, 0, null, null, lCoveyCopyAction, lCoveyMoveAction, lCoveyRejectAction);

    public static void QCoveyDropRun<QCoveyElement>(
        object? lCoveyContext, object? lCoveyTargetContext, object? lCoveyTransfer, object? lCoveyRows,
        object? lCoveyFiles, string lCoveyEffects, bool lCoveyHandleFlag, bool lCoveyDropFlag,
        double lCoveyOrdinate, Func<int, QCoveyElement?>? lCoveyItemReader,
        Func<QCoveyElement, (double Top, double Height)>? lCoveySpanReader,
        Action lCoveyCopyAction, Action lCoveyMoveAction, Action lCoveyRejectAction)
        where QCoveyElement : class
    {
        if (lCoveyContext is QCoveyEntrance lCoveyTarget)
        {
            bool lCoveyAllFlag = lCoveyEffects.Contains("All", StringComparison.Ordinal);
            QCoveyCard? lCoveyCard = lCoveyTargetContext as QCoveyCard;
            int lCoveySlot = lCoveyDropFlag && lCoveyCard is not null
                ? QCoveyCourse.QCoveySlotResolve(
                    lCoveyOrdinate, lCoveyCard.QCoveyRowList.Count, lCoveyItemReader, lCoveySpanReader)
                : 0;
            lCoveyTarget.QCoveyDropHandle(
                lCoveyCard, lCoveySlot, lCoveyTransfer, lCoveyRows, lCoveyFiles,
                lCoveyAllFlag || lCoveyEffects.Contains("Copy", StringComparison.Ordinal),
                lCoveyAllFlag || lCoveyEffects.Contains("Move", StringComparison.Ordinal),
                lCoveyHandleFlag, lCoveyDropFlag, lCoveyCopyAction, lCoveyMoveAction, lCoveyRejectAction);
        }
    }

    private void QCoveyResolveRun(string? lCoveyMode) =>
        QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyGroupResolve(
            lCoveyTab,
            string.Equals(lCoveyMode, "Strict", StringComparison.Ordinal)
                ? LCoveyMatchMode.LCoveyStrictMode
                : LCoveyMatchMode.LCoveyLooseMode));

    private void QCoveyPathRemove(QCoveyRow? lCoveyRow)
    {
        if (lCoveyRow is not null)
        {
            QCoveyActionRun(lCoveyTab =>
                _qCoveyRoute.LCoveyPathRemove(lCoveyTab, lCoveyRow.QCoveyRowGroup, lCoveyRow.QCoveyRowPath));
        }
    }

    private void QCoveyEditorStart(Guid lCoveyGroup)
    {
        if (!_qCoveyOpenFlag || _qCoveyTab == Guid.Empty) { return; }
        if (_qCoveyEditorCard is not null) { QCoveyEditorCommit(false); }
        if (QCoveyCardList.FirstOrDefault(lCoveyItem => lCoveyItem.QCoveyCardId == lCoveyGroup)
            is not { } lCoveyCard)
        { return; }

        lCoveyCard.QCoveyCardDraft = lCoveyCard.QCoveyCardName;
        _qCoveyEditorCard = lCoveyCard;
        lCoveyCard.QCoveyCardEditing = true;
    }

    private void QCoveyEditorCommit(bool lCoveyFocusFlag)
    {
        if (_qCoveyEditorCard is not { } lCoveyCard) { return; }
        Action? lCoveyRestoreAction = lCoveyFocusFlag ? _qCoveyRestoreAction : null;
        Guid lCoveyGroup = lCoveyCard.QCoveyCardId;
        string lCoveyDraft = lCoveyCard.QCoveyCardDraft;
        string lCoveyCurrent = lCoveyCard.QCoveyCardName;
        QCoveyEditorCancel(false);
        if (!string.Equals(lCoveyDraft, lCoveyCurrent, StringComparison.Ordinal))
        {
            QCoveyActionRun(lCoveyTab => _qCoveyRoute.LCoveyGroupUpdate(lCoveyTab, lCoveyGroup, lCoveyDraft),
                lCoveyRenameFlag: true);
        }
        lCoveyRestoreAction?.Invoke();
    }

    private void QCoveyEditorCancel(bool lCoveyFocusFlag)
    {
        if (_qCoveyEditorCard is not { } lCoveyCard) { return; }
        Action? lCoveyRestoreAction = lCoveyFocusFlag ? _qCoveyRestoreAction : null;
        _qCoveyRestoreAction = null;
        _qCoveyEditorCard = null;
        lCoveyCard.QCoveyCardEditing = false;
        lCoveyRestoreAction?.Invoke();
    }

    private void QCoveyActionRun(Func<Guid, LCoveyVerdict> lCoveyAction, bool lCoveyRenameFlag = false)
    {
        if (_qCoveyOpenFlag && _qCoveyTab != Guid.Empty)
        { _ = QCoveyEditApply(lCoveyAction(_qCoveyTab), lCoveyRenameFlag); }
    }

    private bool QCoveyEditApply(LCoveyVerdict lCoveyVerdict, bool lCoveyRenameFlag = false)
    {
        bool lCoveyAcceptance = lCoveyVerdict is LCoveyVerdict.LCoveyAcceptance or LCoveyVerdict.LCoveyStasis;
        QCoveyViewDraw(lCoveyAcceptance ? "Group.Header.Title" : lCoveyVerdict switch
        {
            LCoveyVerdict.LCoveyReasonAbsence => "Action.Reason.TabAbsence",
            LCoveyVerdict.LCoveyReasonEmptiness when lCoveyRenameFlag => "Group.Name.Required",
            _ => "Action.Reason.Incompatibility",
        });
        return lCoveyAcceptance;
    }

    private void QCoveyViewDraw(string lCoveyTitle = "Group.Header.Title")
    {
        if (!_qCoveyOpenFlag) { return; }
        QCoveyTitleLabel = _qCoveyGlossary(lCoveyTitle);
        LCoveyBoard? lCoveyReply = _qCoveyTab == Guid.Empty ? null : _qCoveyRoute.LCoveyBoardRead(_qCoveyTab);
        QCoveyActionState = lCoveyReply is { LCoveyVerdict: LCoveyVerdict.LCoveyAcceptance };
        if (lCoveyReply is { LCoveyVerdict: LCoveyVerdict.LCoveyAcceptance } lCoveyView)
        {
            if (QCoveyCourse.QCoveyBoardMatch(
                QCoveyCardList, lCoveyView, QCoveyAutoState, QCoveyStrictState, QCoveyFirstState))
            {
                if (_qCoveyEditorCard is { } lCoveyEditorCard
                    && !QCoveyCardList.Any(lCoveyItem => lCoveyItem.QCoveyCardId == lCoveyEditorCard.QCoveyCardId))
                { QCoveyEditorCancel(false); }
                QCoveyNoticeLabel = _qCoveyGlossary(QCoveyAutoState ? "Group.Empty.Auto" : "Group.Empty.Notice");
                return;
            }
            QCoveyEditorCancel(false);
            QCoveyAutoState = lCoveyView.LCoveyBoardMode == LCoveyMode.LCoveyModeAuto;
            QCoveyStrictState = lCoveyView.LCoveyBoardCriterion == LCoveyMatchMode.LCoveyStrictMode;
            QCoveyFirstState = lCoveyView.LCoveyBoardNaming == LCoveyNaming.LCoveyFirstNaming;
            OnPropertyChanged(nameof(QCoveyAutoState)); OnPropertyChanged(nameof(QCoveyManualState));
            OnPropertyChanged(nameof(QCoveyStrictState)); OnPropertyChanged(nameof(QCoveyLooseState));
            OnPropertyChanged(nameof(QCoveyFirstState)); OnPropertyChanged(nameof(QCoveyRemoveState));
            QCoveyNoticeLabel = _qCoveyGlossary(QCoveyAutoState ? "Group.Empty.Auto" : "Group.Empty.Notice");
            QCoveyCourse.QCoveyCardSync(QCoveyCardList, lCoveyView, QCoveyCaption);
            return;
        }
        QCoveyEditorCancel(false);
        QCoveyCardList.Clear();
        QCoveyNoticeLabel = lCoveyReply is null ? string.Empty : _qCoveyGlossary("Action.Reason.Missing");
    }

    private void QCoveyDropHandle(
        QCoveyCard? lCoveyTarget, int lCoveySlot, object? lCoveyTransfer, object? lCoveyRows, object? lCoveyFiles,
        bool lCoveyCopyFlag, bool lCoveyMoveFlag, bool lCoveyHandleFlag, bool lCoveyDropFlag,
        Action lCoveyCopyAction, Action lCoveyMoveAction, Action lCoveyRejectAction)
    {
        if (lCoveyHandleFlag) { return; }
        Guid lCoveyTab = _qCoveyTab;
        if (!_qCoveyOpenFlag || lCoveyTab == Guid.Empty) { lCoveyRejectAction(); return; }
        if (lCoveyTransfer is QCoveyTransfer lCoveyTransferItem)
        {
            bool lCoveyAcceptance = lCoveyMoveFlag && (!lCoveyDropFlag || QCoveyEditApply(lCoveyTarget is null
                ? _qCoveyRoute.LCoveyGroupCreate(lCoveyTab, true, lCoveyTransferItem.QCoveyTransferGroup,
                    QCoveyCourse.QCoveyNameBuild(_qCoveyGlossary, QCoveyCardList.Count),
                    [lCoveyTransferItem.QCoveyTransferPath]).LCoveyVerdict
                : _qCoveyRoute.LCoveyGroupMove(lCoveyTab, lCoveyTransferItem.QCoveyTransferGroup,
                    lCoveyTarget.QCoveyCardId, lCoveyTransferItem.QCoveyTransferPath,
                    nuint.CreateChecked(QCoveyCourse.QCoveyIndexResolve(
                        lCoveyTarget, lCoveyTransferItem, lCoveySlot)))));
            if (lCoveyAcceptance) { lCoveyMoveAction(); } else { lCoveyRejectAction(); }
            return;
        }
        if (lCoveyRows is QLadingTransfer lCoveyList)
        {
            bool lCoveyAcceptance = lCoveyCopyFlag && (!lCoveyDropFlag || QCoveyEditApply(lCoveyTarget is null
                ? _qCoveyRoute.LCoveyGroupCreate(lCoveyTab, false, Guid.Empty,
                    QCoveyCourse.QCoveyNameBuild(_qCoveyGlossary, QCoveyCardList.Count),
                    lCoveyList.QLadingTransferPath).LCoveyVerdict
                : _qCoveyRoute.LCoveyGroupInsert(lCoveyTab, lCoveyTarget.QCoveyCardId,
                    nuint.CreateChecked(lCoveySlot), lCoveyList.QLadingTransferPath)));
            if (lCoveyAcceptance) { lCoveyCopyAction(); } else { lCoveyRejectAction(); }
            return;
        }
        if (lCoveyFiles is string[] { Length: > 0 } lCoveyFileList && _qCoveyFilePort is { } lCoveyFilePort)
        {
            bool lCoveyAcceptance = lCoveyCopyFlag && (lCoveyDropFlag
                ? lCoveyFilePort.QCoveyFileAdd(lCoveyTab, lCoveyFileList)
                : lCoveyFilePort.QCoveyFileCheck(lCoveyTab, lCoveyFileList) && lCoveyTab == _qCoveyTab);
            if (lCoveyAcceptance) { lCoveyCopyAction(); } else { lCoveyRejectAction(); }
            return;
        }
        lCoveyRejectAction();
    }
}

using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QWeirEntrance : ObservableObject
{
    private readonly LWeirEntrance _qWeirRoute;
    private readonly LRiggingEntrance _qWeirRigging;
    private readonly Func<string, string> _qWeirGlossary;
    private readonly HashSet<Guid> _qWeirFoldPool = [];
    private readonly QWeirDrag _qWeirDrag = new();
    private bool _qWeirOpenFlag;
    private Guid _qWeirTab, _qWeirSelectionId;

    [ObservableProperty] private bool _qWeirEmptyState = true;
    [ObservableProperty] private bool _qWeirRemainderAccess = true;
    [ObservableProperty] private bool _qWeirRemoveAccess;
    [ObservableProperty] private bool _qWeirTrayState;
    [ObservableProperty] private string _qWeirTitleLabel = string.Empty;
    [ObservableProperty] private string _qWeirEmptyLabel = string.Empty;
    [ObservableProperty] private string _qWeirAddTip = string.Empty;
    [ObservableProperty] private string _qWeirRemoveTip = string.Empty;
    [ObservableProperty] private string _qWeirFilenameLabel = string.Empty;
    [ObservableProperty] private string _qWeirPatternLabel = string.Empty;
    [ObservableProperty] private string _qWeirRemainderLabel = string.Empty;
    [ObservableProperty] private bool _qWeirDragState;
    [ObservableProperty] private double _qWeirDragAbscissa;
    [ObservableProperty] private double _qWeirDragOrdinate;
    [ObservableProperty] private string _qWeirNoticeWording = string.Empty;
    [ObservableProperty] private bool _qWeirNoticeState;

    private QWeirEntrance(
        LWeirEntrance qWeirRoute, LRiggingEntrance qWeirRigging, Func<string, string> qWeirGlossary)
    {
        (_qWeirRoute, _qWeirRigging, _qWeirGlossary) = (qWeirRoute, qWeirRigging, qWeirGlossary);
        QWeirAddAction = new RelayCommand(QWeirTrayOpen);
        QWeirFilenameAction = new RelayCommand(() => QWeirFormAdd(LWeirForm.LWeirFormFilename));
        QWeirPatternAction = new RelayCommand(() => QWeirFormAdd(LWeirForm.LWeirFormPattern));
        QWeirRemainderAction = new RelayCommand(() => QWeirFormAdd(LWeirForm.LWeirFormRemainder));
        QWeirRemoveAction = new RelayCommand(QWeirSelectionRemove);
        QWeirMoveAction = new RelayCommand<int>(QWeirSelectionMove);
    }

    public ObservableCollection<QWeirRule> QWeirRuleList { get; } = [];
    public IRelayCommand QWeirAddAction { get; }
    public IRelayCommand QWeirFilenameAction { get; }
    public IRelayCommand QWeirPatternAction { get; }
    public IRelayCommand QWeirRemainderAction { get; }
    public IRelayCommand QWeirRemoveAction { get; }
    public IRelayCommand<int> QWeirMoveAction { get; }

    public static QWeirEntrance QWeirEntranceCreate(
        LWeirEntrance qWeirRoute, LRiggingEntrance qWeirRigging, Func<string, string> qWeirGlossary) =>
        new(qWeirRoute, qWeirRigging, qWeirGlossary);

    public void QWeirEntranceOpen()
    {
        if (_qWeirOpenFlag) { return; }
        _qWeirOpenFlag = true;
        QWeirCaptionApply();
    }

    public void QWeirEntranceClose()
    {
        if (!_qWeirOpenFlag) { return; }
        QWeirEntranceShow(Guid.Empty);
        _qWeirOpenFlag = false;
        _qWeirFoldPool.Clear();
    }

    public void QWeirEntranceShow(Guid qWeirTab)
    {
        if (!_qWeirOpenFlag) { return; }
        QWeirDragClear();
        QWeirTrayState = false;
        _qWeirTab = qWeirTab;
        if (qWeirTab == Guid.Empty)
        {
            _qWeirSelectionId = Guid.Empty;
            QWeirRuleList.Clear();
            QWeirEmptyState = true;
            QWeirRemainderAccess = true;
            QWeirRemoveAccess = false;
            QWeirNoticeApply(string.Empty);
            return;
        }
        QWeirViewApply(_qWeirRoute.LWeirEntranceRead(qWeirTab));
    }

    public static void QWeirRuleSelect(object? qWeirContext, object? qWeirRuleContext)
    {
        if (qWeirContext is QWeirEntrance { _qWeirOpenFlag: true } qWeirTarget
            && qWeirRuleContext is QWeirRule qWeirRule)
        { qWeirTarget.QWeirRuleSelect(qWeirRule.QWeirRuleId); }
    }

    public static void QWeirDragPrepare(
        object? qWeirContext, object? qWeirRuleContext,
        double qWeirOffsetAbscissa, double qWeirOffsetOrdinate)
    {
        if (qWeirContext is not QWeirEntrance { _qWeirOpenFlag: true } qWeirTarget
            || qWeirRuleContext is not QWeirRule { QWeirRemainderState: false } qWeirRule)
        { return; }
        qWeirTarget._qWeirDrag.QWeirDragPrepare(qWeirRule, qWeirOffsetAbscissa, qWeirOffsetOrdinate);
        qWeirTarget.QWeirDragAbscissa = qWeirOffsetAbscissa;
        qWeirTarget.QWeirDragOrdinate = qWeirOffsetOrdinate;
    }

    public static void QWeirDragStart(object? qWeirContext, double qWeirAbscissa, double qWeirOrdinate)
    {
        if (qWeirContext is QWeirEntrance { _qWeirOpenFlag: true } qWeirTarget)
        { _ = qWeirTarget._qWeirDrag.QWeirDragStart(qWeirAbscissa, qWeirOrdinate); }
    }

    public static void QWeirDragMove<QWeirCard>(
        object? qWeirContext, string qWeirButton,
        double qWeirAbscissa, double qWeirOrdinate, double qWeirPointer,
        Func<int, QWeirCard?> qWeirItemReader, Func<QWeirCard, (double, double)> qWeirSpanReader,
        Action<QWeirCard> qWeirCaptureAction, Action<double, double> qWeirGhostAction)
        where QWeirCard : class
    {
        if (qWeirContext is not QWeirEntrance { _qWeirOpenFlag: true } qWeirTarget
            || qWeirTarget._qWeirDrag.QWeirDragRule is not { } qWeirRule
            || !qWeirTarget._qWeirDrag.QWeirDragCheck(string.Equals(qWeirButton, "Pressed", StringComparison.Ordinal)))
        { return; }
        if (!qWeirTarget._qWeirDrag.QWeirDragState)
        {
            if (!qWeirTarget._qWeirDrag.QWeirDragResolve(
                qWeirAbscissa, qWeirOrdinate, qWeirTarget._qWeirRigging.LRiggingEntranceRead()))
            { return; }
            int qWeirSource = qWeirTarget.QWeirRuleList.IndexOf(qWeirRule);
            QWeirCard? qWeirCard = qWeirSource >= 0 ? qWeirItemReader(qWeirSource) : null;
            if (qWeirCard is null) { qWeirTarget.QWeirDragClear(); return; }
            qWeirRule.QWeirDragState = true;
            qWeirTarget.QWeirDragState = true;
            qWeirCaptureAction(qWeirCard);
        }
        qWeirGhostAction(
            qWeirAbscissa - qWeirTarget._qWeirDrag.QWeirDragAbscissa,
            qWeirOrdinate - qWeirTarget._qWeirDrag.QWeirDragOrdinate);
        double[] qWeirCenters = Enumerable.Range(0, qWeirTarget.QWeirRuleList.Count)
            .Select(qWeirItemReader).OfType<QWeirCard>()
            .Select(qWeirCard =>
            {
                (double qWeirTop, double qWeirHeight) = qWeirSpanReader(qWeirCard);
                return QWeirDrag.QWeirCenterRead(qWeirTop, qWeirHeight);
            }).ToArray();
        qWeirTarget.QWeirRuleMove(qWeirRule, QWeirDrag.QWeirIndexRead(qWeirPointer, qWeirCenters));
    }

    public static void QWeirDragRelease(object? qWeirContext, Action qWeirReleaseAction)
    {
        if (qWeirContext is QWeirEntrance qWeirTarget && qWeirTarget._qWeirDrag.QWeirDragRelease())
        { qWeirTarget.QWeirDragClear(); qWeirReleaseAction(); }
    }

    public static void QWeirDragCancel(object? qWeirContext, Action qWeirReleaseAction)
    {
        if (qWeirContext is QWeirEntrance qWeirTarget)
        { qWeirTarget.QWeirDragClear(); qWeirReleaseAction(); }
    }

    private void QWeirCaptionApply()
    {
        QWeirTitleLabel = _qWeirGlossary("Inspector.Funnel.Title");
        QWeirEmptyLabel = _qWeirGlossary("Inspector.Funnel.Empty");
        QWeirAddTip = _qWeirGlossary("Inspector.Funnel.Add");
        QWeirRemoveTip = _qWeirGlossary("Inspector.Funnel.Remove");
        QWeirFilenameLabel = _qWeirGlossary("Inspector.Funnel.Filename");
        QWeirPatternLabel = _qWeirGlossary("Inspector.Funnel.Regex");
        QWeirRemainderLabel = _qWeirGlossary("Inspector.Funnel.Remainder");
    }

    private void QWeirTrayOpen() => QWeirTrayState = true;

    private void QWeirFormAdd(LWeirForm qWeirForm)
    {
        QWeirTrayState = false;
        if (_qWeirTab != Guid.Empty) { QWeirResultApply(_qWeirRoute.LWeirEntranceAdd(_qWeirTab, qWeirForm, out _)); }
    }

    private void QWeirSelectionRemove()
    {
        if (_qWeirSelectionId != Guid.Empty) { QWeirRuleRemove(_qWeirSelectionId); }
    }

    private void QWeirRuleRemove(Guid qWeirRuleId)
    {
        if (_qWeirTab == Guid.Empty) { return; }
        _qWeirFoldPool.Remove(qWeirRuleId);
        QWeirResultApply(_qWeirRoute.LWeirEntranceRemove(_qWeirTab, qWeirRuleId));
    }

    private void QWeirRuleSelect(Guid qWeirRuleId)
    {
        if (_qWeirTab == Guid.Empty || _qWeirSelectionId == qWeirRuleId) { return; }
        QWeirResultApply(_qWeirRoute.LWeirEntranceSelect(_qWeirTab, true, qWeirRuleId, out _));
    }

    private void QWeirFoldToggle(Guid qWeirRuleId)
    {
        bool qWeirFoldFlag = !_qWeirFoldPool.Remove(qWeirRuleId);
        if (qWeirFoldFlag) { _qWeirFoldPool.Add(qWeirRuleId); }
        QWeirRule? qWeirRule = QWeirRuleList.FirstOrDefault(qWeirItem => qWeirItem.QWeirRuleId == qWeirRuleId);
        if (qWeirRule is not null) { qWeirRule.QWeirFoldState = qWeirFoldFlag; }
    }

    private void QWeirSelectionMove(int qWeirDelta)
    {
        if (_qWeirSelectionId == Guid.Empty) { return; }
        QWeirRule? qWeirRule = QWeirRuleList.FirstOrDefault(qWeirItem => qWeirItem.QWeirRuleId == _qWeirSelectionId);
        if (qWeirRule is null || qWeirRule.QWeirRemainderState) { return; }
        int qWeirSource = QWeirRuleList.IndexOf(qWeirRule);
        int qWeirTarget = qWeirDelta > 0 ? qWeirSource + qWeirDelta + 1 : qWeirSource + qWeirDelta;
        QWeirRuleMove(qWeirRule, qWeirTarget);
    }

    private void QWeirRuleMove(QWeirRule qWeirRule, int qWeirTargetIndex)
    {
        if (_qWeirTab == Guid.Empty || qWeirRule.QWeirRemainderState) { return; }
        int qWeirSource = QWeirRuleList.IndexOf(qWeirRule);
        int qWeirLimit = QWeirRuleList.Count - (QWeirRemainderAccess ? 0 : 1);
        if (qWeirSource < 0 || qWeirSource >= qWeirLimit || qWeirLimit <= 1) { return; }
        int qWeirSlot = Math.Clamp(qWeirTargetIndex, 0, qWeirLimit);
        int qWeirPosition = Math.Clamp(qWeirSource < qWeirSlot ? qWeirSlot - 1 : qWeirSlot, 0, qWeirLimit - 1);
        if (qWeirPosition == qWeirSource) { return; }
        QWeirResultApply(_qWeirRoute.LWeirEntranceMove(
            _qWeirTab, qWeirRule.QWeirRuleId, nuint.CreateChecked(qWeirPosition), out _));
    }

    private void QWeirClauseUpdate(Guid qWeirRuleId, LWeirKind qWeirKind, string qWeirValue)
    {
        if (_qWeirTab != Guid.Empty)
        { QWeirResultApply(_qWeirRoute.LWeirEntranceUpdate(_qWeirTab, qWeirRuleId, qWeirKind, qWeirValue, out _)); }
    }

    private void QWeirClauseChange(Guid qWeirRuleId, LWeirKind qWeirKind, bool qWeirCase)
    {
        if (_qWeirTab != Guid.Empty)
        { QWeirResultApply(_qWeirRoute.LWeirEntranceChange(_qWeirTab, qWeirRuleId, qWeirKind, qWeirCase, out _)); }
    }

    private void QWeirClauseAttach(Guid qWeirRuleId, LWeirKind qWeirKind, LWeirJoin qWeirJoin)
    {
        if (_qWeirTab != Guid.Empty)
        { QWeirResultApply(_qWeirRoute.LWeirEntranceAttach(_qWeirTab, qWeirRuleId, qWeirKind, qWeirJoin, out _)); }
    }

    private void QWeirPatternSet(Guid qWeirRuleId, string qWeirPattern)
    {
        if (_qWeirTab != Guid.Empty)
        { QWeirResultApply(_qWeirRoute.LWeirEntranceParse(_qWeirTab, qWeirRuleId, qWeirPattern, out _)); }
    }

    private void QWeirWholeSet(Guid qWeirRuleId, bool qWeirWholeState)
    {
        if (_qWeirTab != Guid.Empty)
        { QWeirResultApply(_qWeirRoute.LWeirEntranceMatch(_qWeirTab, qWeirRuleId, qWeirWholeState, out _)); }
    }

    private void QWeirTargetSelect(Guid qWeirRuleId, Guid qWeirTargetId)
    {
        if (_qWeirTab != Guid.Empty)
        {
            QWeirResultApply(_qWeirRoute.LWeirEntranceSend(
                _qWeirTab, qWeirRuleId, qWeirTargetId != Guid.Empty, qWeirTargetId, out _));
        }
    }

    private void QWeirResultApply(LWeirVerdict qWeirVerdict)
    {
        QWeirNoticeApply(QWeirReplyRead(qWeirVerdict));
        if (_qWeirTab != Guid.Empty) { QWeirViewApply(_qWeirRoute.LWeirEntranceRead(_qWeirTab)); }
    }

    private void QWeirViewApply(LWeirView qWeirView)
    {
        if (qWeirView.LWeirVerdict != LWeirVerdict.LWeirAcceptance)
        {
            QWeirNoticeApply(QWeirReplyRead(qWeirView.LWeirVerdict));
            return;
        }
        QWeirTarget[] qWeirTargets = QWeirTargetsBuild(qWeirView.LWeirTargetList);
        _qWeirSelectionId = qWeirView.LWeirSelectionPresence ? qWeirView.LWeirSelectionId : Guid.Empty;
        Dictionary<Guid, QWeirRule> qWeirRuleMap = QWeirRuleList.ToDictionary(qWeirItem => qWeirItem.QWeirRuleId);
        HashSet<Guid> qWeirActivePool = [];
        int qWeirIndex = 0;
        foreach (LWeirRule qWeirSource in qWeirView.LWeirRuleList)
        {
            qWeirActivePool.Add(qWeirSource.LWeirRuleId);
            if (!qWeirRuleMap.TryGetValue(qWeirSource.LWeirRuleId, out QWeirRule? qWeirRule))
            {
                qWeirRule = QWeirRuleBuild(qWeirSource);
                QWeirRuleList.Insert(qWeirIndex, qWeirRule);
            }
            else
            {
                int qWeirCurrent = QWeirRuleList.IndexOf(qWeirRule);
                if (qWeirCurrent != qWeirIndex) { QWeirRuleList.Move(qWeirCurrent, qWeirIndex); }
            }
            qWeirRule.QWeirRuleApply(
                qWeirSource, qWeirIndex + 1, qWeirSource.LWeirRuleId == _qWeirSelectionId,
                _qWeirFoldPool.Contains(qWeirSource.LWeirRuleId), qWeirTargets);
            qWeirIndex++;
        }
        for (int qWeirTail = QWeirRuleList.Count - 1; qWeirTail >= qWeirView.LWeirRuleList.Length; qWeirTail--)
        { QWeirRuleList.RemoveAt(qWeirTail); }
        _qWeirFoldPool.IntersectWith(qWeirActivePool);
        QWeirEmptyState = QWeirRuleList.Count == 0;
        QWeirRemainderAccess = !qWeirView.LWeirRuleList.Any(
            qWeirItem => qWeirItem.LWeirForm == LWeirForm.LWeirFormRemainder);
        QWeirRemoveAccess = _qWeirSelectionId != Guid.Empty && qWeirActivePool.Contains(_qWeirSelectionId);
    }

    private QWeirTarget[] QWeirTargetsBuild(LWeirTarget[] qWeirList)
    {
        List<QWeirTarget> qWeirTargets = new(qWeirList.Length + 1)
        {
            new(Guid.Empty, _qWeirGlossary("Inspector.Funnel.RelayNone"), string.Empty),
        };
        foreach (LWeirTarget qWeirItem in qWeirList)
        {
            string qWeirCaption = QGantryEntrance.QGantryTitleRead(
                new(qWeirItem.LWeirTargetId, qWeirItem.LWeirTargetKind, qWeirItem.LWeirNamePresence,
                    qWeirItem.LWeirName, qWeirItem.LWeirOrdinalPresence, qWeirItem.LWeirOrdinal, false),
                _qWeirGlossary);
            qWeirTargets.Add(new(qWeirItem.LWeirTargetId, qWeirCaption, QWeirIconRead(qWeirItem.LWeirTargetKind)));
        }
        return [.. qWeirTargets];
    }

    private QWeirRule QWeirRuleBuild(LWeirRule qWeirSource)
    {
        Guid qWeirId = qWeirSource.LWeirRuleId;
        IReadOnlyList<QWeirClause> qWeirClauses = qWeirSource.LWeirForm == LWeirForm.LWeirFormFilename
            ? QWeirClause.QWeirClauseCreate(
                _qWeirGlossary,
                (qWeirKind, qWeirValue) => QWeirClauseUpdate(qWeirId, qWeirKind, qWeirValue),
                (qWeirKind, qWeirCase) => QWeirClauseChange(qWeirId, qWeirKind, qWeirCase),
                (qWeirKind, qWeirJoin) => QWeirClauseAttach(qWeirId, qWeirKind, qWeirJoin))
            : [];
        return new(
            qWeirId, qWeirSource.LWeirForm, QWeirTitleRead(qWeirSource.LWeirForm),
            _qWeirGlossary("Inspector.Funnel.Minimize"), _qWeirGlossary("Inspector.Funnel.Maximize"),
            _qWeirGlossary("Inspector.Funnel.Remove"), _qWeirGlossary("Inspector.Funnel.Relay"),
            _qWeirGlossary("Inspector.Funnel.Whole"), qWeirClauses,
            QWeirRuleSelect, QWeirFoldToggle, QWeirRuleRemove,
            QWeirPatternSet, QWeirWholeSet, QWeirTargetSelect);
    }

    private void QWeirDragClear()
    {
        if (_qWeirDrag.QWeirDragRule is { } qWeirRule) { qWeirRule.QWeirDragState = false; }
        _qWeirDrag.QWeirDragClear();
        QWeirDragState = false;
    }

    private void QWeirNoticeApply(string qWeirMessage)
    {
        QWeirNoticeWording = qWeirMessage;
        QWeirNoticeState = qWeirMessage.Length > 0;
    }

    private string QWeirTitleRead(LWeirForm qWeirForm) => qWeirForm switch
    {
        LWeirForm.LWeirFormPattern => _qWeirGlossary("Inspector.Funnel.Regex"),
        LWeirForm.LWeirFormRemainder => _qWeirGlossary("Inspector.Funnel.Remainder"),
        _ => _qWeirGlossary("Inspector.Funnel.Filename"),
    };

    private string QWeirReplyRead(LWeirVerdict qWeirVerdict) =>
        qWeirVerdict == LWeirVerdict.LWeirAcceptance ? string.Empty : _qWeirGlossary(qWeirVerdict switch
        {
            LWeirVerdict.LWeirReasonUnsuitability => "Funnel.Refusal.Unsuitability",
            LWeirVerdict.LWeirUnknownReason => "Funnel.Refusal.Unknown",
            LWeirVerdict.LWeirReasonMismatch => "Funnel.Refusal.Mismatch",
            LWeirVerdict.LWeirReasonJoin => "Funnel.Refusal.Join",
            LWeirVerdict.LWeirReasonDuplicate => "Funnel.Refusal.Duplicate",
            LWeirVerdict.LWeirReasonBoundary => "Funnel.Refusal.Boundary",
            LWeirVerdict.LWeirUnreachableReason => "Funnel.Refusal.Unreachable",
            _ => "Funnel.Refusal.Unavailability",
        });

    private static string QWeirIconRead(LQuireKind qWeirKind) => qWeirKind switch
    {
        LQuireKind.LQuireKindDivision => "Split",
        LQuireKind.LQuireKindEdit => "Edit",
        LQuireKind.LQuireKindFix => "Fix",
        LQuireKind.LQuireKindAudio => "Audio",
        LQuireKind.LQuireKindConversion => "Convert",
        LQuireKind.LQuireKindMerger => "Merge",
        LQuireKind.LQuireKindChannel => "Funnel",
        _ => "Worklist",
    };
}

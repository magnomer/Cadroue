using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QWeirRule : ObservableObject
{
    private readonly Action<Guid> _qWeirSelectAction;
    private readonly Action<Guid> _qWeirFoldAction;
    private readonly Action<Guid> _qWeirRemoveAction;
    private readonly Action<Guid, string> _qWeirPatternAction;
    private readonly Action<Guid, bool> _qWeirWholeAction;
    private readonly Action<Guid, Guid> _qWeirTargetAction;
    private readonly string _qWeirMinimizeTip;
    private readonly string _qWeirMaximizeTip;
    private string _qWeirRulePattern = string.Empty;
    private bool _qWeirWholeState;
    private bool _qWeirFoldState;
    private Guid _qWeirTargetId;
    private QWeirTarget? _qWeirRuleTarget;
    private bool _qWeirSyncFlag;

    [ObservableProperty] private int _qWeirRuleOrder;
    [ObservableProperty] private bool _qWeirSelectionState;
    [ObservableProperty] private bool _qWeirDragState;
    [ObservableProperty] private IReadOnlyList<QWeirTarget> _qWeirTargetList = [];

    internal QWeirRule(
        Guid qWeirRuleId,
        LWeirForm qWeirForm,
        string qWeirRuleTitle,
        string qWeirMinimizeTip,
        string qWeirMaximizeTip,
        string qWeirRemoveTip,
        string qWeirRelayLabel,
        string qWeirWholeLabel,
        IReadOnlyList<QWeirClause> qWeirClauseList,
        Action<Guid> qWeirSelectAction,
        Action<Guid> qWeirFoldAction,
        Action<Guid> qWeirRemoveAction,
        Action<Guid, string> qWeirPatternAction,
        Action<Guid, bool> qWeirWholeAction,
        Action<Guid, Guid> qWeirTargetAction)
    {
        QWeirRuleId = qWeirRuleId;
        QWeirRuleTitle = qWeirRuleTitle;
        _qWeirMinimizeTip = qWeirMinimizeTip;
        _qWeirMaximizeTip = qWeirMaximizeTip;
        QWeirRemoveTip = qWeirRemoveTip;
        QWeirRelayLabel = qWeirRelayLabel;
        QWeirWholeLabel = qWeirWholeLabel;
        QWeirFilenameState = qWeirForm == LWeirForm.LWeirFormFilename;
        QWeirPatternState = qWeirForm == LWeirForm.LWeirFormPattern;
        QWeirRemainderState = qWeirForm == LWeirForm.LWeirFormRemainder;
        QWeirClauseList = qWeirClauseList;
        _qWeirSelectAction = qWeirSelectAction;
        _qWeirFoldAction = qWeirFoldAction;
        _qWeirRemoveAction = qWeirRemoveAction;
        _qWeirPatternAction = qWeirPatternAction;
        _qWeirWholeAction = qWeirWholeAction;
        _qWeirTargetAction = qWeirTargetAction;
        QWeirSelectAction = new RelayCommand(() => _qWeirSelectAction(QWeirRuleId));
        QWeirFoldAction = new RelayCommand(() => _qWeirFoldAction(QWeirRuleId));
        QWeirRemoveAction = new RelayCommand(() => _qWeirRemoveAction(QWeirRuleId));
    }

    public Guid QWeirRuleId { get; }
    public string QWeirRuleTitle { get; }
    public string QWeirRemoveTip { get; }
    public string QWeirRelayLabel { get; }
    public string QWeirWholeLabel { get; }
    public bool QWeirFilenameState { get; }
    public bool QWeirPatternState { get; }
    public bool QWeirRemainderState { get; }
    public bool QWeirBodyState => !_qWeirFoldState;
    public string QWeirFoldTip => _qWeirFoldState ? _qWeirMaximizeTip : _qWeirMinimizeTip;
    public IReadOnlyList<QWeirClause> QWeirClauseList { get; }
    public IRelayCommand QWeirSelectAction { get; }
    public IRelayCommand QWeirFoldAction { get; }
    public IRelayCommand QWeirRemoveAction { get; }

    public bool QWeirFoldState
    {
        get => _qWeirFoldState;
        set
        {
            if (SetProperty(ref _qWeirFoldState, value))
            {
                OnPropertyChanged(nameof(QWeirBodyState));
                OnPropertyChanged(nameof(QWeirFoldTip));
            }
        }
    }

    public string QWeirRulePattern
    {
        get => _qWeirRulePattern;
        set
        {
            string qWeirWording = value ?? string.Empty;
            if (SetProperty(ref _qWeirRulePattern, qWeirWording) && !_qWeirSyncFlag)
            { _qWeirPatternAction(QWeirRuleId, qWeirWording); }
        }
    }

    public bool QWeirWholeState
    {
        get => _qWeirWholeState;
        set
        {
            if (SetProperty(ref _qWeirWholeState, value) && !_qWeirSyncFlag)
            { _qWeirWholeAction(QWeirRuleId, value); }
        }
    }

    public Guid QWeirTargetId
    {
        get => _qWeirTargetId;
        set
        {
            if (SetProperty(ref _qWeirTargetId, value))
            {
                QWeirTarget? qWeirChoice = QWeirTargetList.FirstOrDefault(
                    qWeirOption => qWeirOption.QWeirTargetId == value);
                _ = SetProperty(ref _qWeirRuleTarget, qWeirChoice, nameof(QWeirRuleTarget));
                if (!_qWeirSyncFlag) { _qWeirTargetAction(QWeirRuleId, value); }
            }
        }
    }

    public QWeirTarget? QWeirRuleTarget
    {
        get => _qWeirRuleTarget;
        set
        {
            if (value is null) { return; }
            if (SetProperty(ref _qWeirRuleTarget, value))
            {
                _ = SetProperty(ref _qWeirTargetId, value.QWeirTargetId, nameof(QWeirTargetId));
                if (!_qWeirSyncFlag) { _qWeirTargetAction(QWeirRuleId, value.QWeirTargetId); }
            }
        }
    }

    internal void QWeirRuleApply(
        LWeirRule qWeirRule,
        int qWeirOrder,
        bool qWeirSelection,
        bool qWeirFold,
        IReadOnlyList<QWeirTarget> qWeirTargets)
    {
        _qWeirSyncFlag = true;
        try
        {
            QWeirRuleOrder = qWeirOrder;
            QWeirSelectionState = qWeirSelection;
            QWeirFoldState = qWeirFold;
            foreach (QWeirClause qWeirClause in QWeirClauseList)
            {
                qWeirClause.QWeirClauseApply(qWeirClause.QWeirClauseKind switch
                {
                    LWeirKind.LWeirKindPrefix => qWeirRule.LWeirPrefix,
                    LWeirKind.LWeirKindEnd => qWeirRule.LWeirEnd,
                    LWeirKind.LWeirKindExtension => qWeirRule.LWeirExtension,
                    _ => qWeirRule.LWeirInclusion,
                });
            }
            string qWeirWording = QWeirEchoResolve(qWeirRule.LWeirPattern, _qWeirRulePattern);
            _ = SetProperty(ref _qWeirRulePattern, qWeirWording, nameof(QWeirRulePattern));
            _ = SetProperty(ref _qWeirWholeState, qWeirRule.LWeirWholeState, nameof(QWeirWholeState));
            bool qWeirTargetFlag = !QWeirTargetList.SequenceEqual(qWeirTargets);
            if (qWeirTargetFlag) { QWeirTargetList = qWeirTargets; }
            Guid qWeirTargetId = qWeirRule.LWeirTargetPresence ? qWeirRule.LWeirTargetTab : Guid.Empty;
            QWeirTarget? qWeirChoice = qWeirTargets.FirstOrDefault(
                qWeirOption => qWeirOption.QWeirTargetId == qWeirTargetId)
                ?? qWeirTargets.FirstOrDefault();
            Guid qWeirOptionId = qWeirChoice?.QWeirTargetId ?? Guid.Empty;
            bool qWeirIdFlag = SetProperty(ref _qWeirTargetId, qWeirOptionId, nameof(QWeirTargetId));
            bool qWeirItemFlag = SetProperty(ref _qWeirRuleTarget, qWeirChoice, nameof(QWeirRuleTarget));
            if (qWeirTargetFlag)
            {
                if (!qWeirIdFlag) { OnPropertyChanged(nameof(QWeirTargetId)); }
                if (!qWeirItemFlag) { OnPropertyChanged(nameof(QWeirRuleTarget)); }
            }
        }
        finally { _qWeirSyncFlag = false; }
    }

    private static string QWeirEchoResolve(string qWeirValue, string qWeirWording) =>
        qWeirWording.Trim() == qWeirValue ? qWeirWording : qWeirValue;
}

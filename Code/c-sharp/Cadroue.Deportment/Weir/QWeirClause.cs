using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QWeirClause : ObservableObject
{
    private readonly Action<LWeirKind, string> _qWeirValueAction;
    private readonly Action<LWeirKind, bool> _qWeirCaseAction;
    private readonly Action<LWeirKind, LWeirJoin> _qWeirJoinAction;
    private readonly string _qWeirMatchTip;
    private readonly string _qWeirLooseTip;
    private string _qWeirClauseValue = string.Empty;
    private bool _qWeirClauseCase;
    private bool _qWeirSyncFlag;

    [ObservableProperty] private bool _qWeirAndState = true;
    [ObservableProperty] private bool _qWeirOrState;

    internal QWeirClause(
        LWeirKind qWeirClauseKind,
        string qWeirClauseLabel,
        bool qWeirJoinState,
        string qWeirAndLabel,
        string qWeirOrLabel,
        string qWeirMatchTip,
        string qWeirLooseTip,
        Action<LWeirKind, string> qWeirValueAction,
        Action<LWeirKind, bool> qWeirCaseAction,
        Action<LWeirKind, LWeirJoin> qWeirJoinAction)
    {
        QWeirClauseKind = qWeirClauseKind;
        QWeirClauseLabel = qWeirClauseLabel;
        QWeirJoinState = qWeirJoinState;
        QWeirAndLabel = qWeirAndLabel;
        QWeirOrLabel = qWeirOrLabel;
        _qWeirMatchTip = qWeirMatchTip;
        _qWeirLooseTip = qWeirLooseTip;
        _qWeirValueAction = qWeirValueAction;
        _qWeirCaseAction = qWeirCaseAction;
        _qWeirJoinAction = qWeirJoinAction;
        QWeirAndAction = new RelayCommand(() => _qWeirJoinAction(QWeirClauseKind, LWeirJoin.LWeirJoinConjunction));
        QWeirOrAction = new RelayCommand(() => _qWeirJoinAction(QWeirClauseKind, LWeirJoin.LWeirJoinDisjunction));
        QWeirCaseAction = new RelayCommand(() => _qWeirCaseAction(QWeirClauseKind, !QWeirClauseCase));
    }

    internal LWeirKind QWeirClauseKind { get; }
    public string QWeirClauseLabel { get; }
    public bool QWeirJoinState { get; }
    public string QWeirAndLabel { get; }
    public string QWeirOrLabel { get; }
    public string QWeirCaseLabel => QWeirClauseCase ? "ABC" : "abc";
    public string QWeirCaseTip => QWeirClauseCase ? _qWeirMatchTip : _qWeirLooseTip;
    public IRelayCommand QWeirAndAction { get; }
    public IRelayCommand QWeirOrAction { get; }
    public IRelayCommand QWeirCaseAction { get; }

    public string QWeirClauseValue
    {
        get => _qWeirClauseValue;
        set
        {
            string qWeirWording = value ?? string.Empty;
            if (SetProperty(ref _qWeirClauseValue, qWeirWording) && !_qWeirSyncFlag)
            { _qWeirValueAction(QWeirClauseKind, qWeirWording); }
        }
    }

    public bool QWeirClauseCase
    {
        get => _qWeirClauseCase;
        set
        {
            if (SetProperty(ref _qWeirClauseCase, value))
            {
                OnPropertyChanged(nameof(QWeirCaseLabel));
                OnPropertyChanged(nameof(QWeirCaseTip));
                if (!_qWeirSyncFlag) { _qWeirCaseAction(QWeirClauseKind, value); }
            }
        }
    }

    internal static QWeirClause[] QWeirClauseCreate(
        Func<string, string> qWeirGlossary,
        Action<LWeirKind, string> qWeirValueAction,
        Action<LWeirKind, bool> qWeirCaseAction,
        Action<LWeirKind, LWeirJoin> qWeirJoinAction)
    {
        string qWeirAndCaption = qWeirGlossary("Inspector.Funnel.And");
        string qWeirOrCaption = qWeirGlossary("Inspector.Funnel.Or");
        string qWeirMatchTip = qWeirGlossary("Inspector.Funnel.CaseOn");
        string qWeirLooseTip = qWeirGlossary("Inspector.Funnel.CaseOff");
        return
        [
            new(LWeirKind.LWeirKindInclusion, qWeirGlossary("Inspector.Funnel.Contains"), false,
                qWeirAndCaption, qWeirOrCaption, qWeirMatchTip, qWeirLooseTip,
                qWeirValueAction, qWeirCaseAction, qWeirJoinAction),
            new(LWeirKind.LWeirKindPrefix, qWeirGlossary("Inspector.Funnel.StartsWith"), true,
                qWeirAndCaption, qWeirOrCaption, qWeirMatchTip, qWeirLooseTip,
                qWeirValueAction, qWeirCaseAction, qWeirJoinAction),
            new(LWeirKind.LWeirKindEnd, qWeirGlossary("Inspector.Funnel.EndsWith"), true,
                qWeirAndCaption, qWeirOrCaption, qWeirMatchTip, qWeirLooseTip,
                qWeirValueAction, qWeirCaseAction, qWeirJoinAction),
            new(LWeirKind.LWeirKindExtension, qWeirGlossary("Inspector.Funnel.Extension"), true,
                qWeirAndCaption, qWeirOrCaption, qWeirMatchTip, qWeirLooseTip,
                qWeirValueAction, qWeirCaseAction, qWeirJoinAction),
        ];
    }

    internal void QWeirClauseApply(LWeirClause qWeirClause)
    {
        _qWeirSyncFlag = true;
        try
        {
            string qWeirWording = QWeirEchoResolve(qWeirClause.LWeirValue, _qWeirClauseValue);
            _ = SetProperty(ref _qWeirClauseValue, qWeirWording, nameof(QWeirClauseValue));
            if (SetProperty(ref _qWeirClauseCase, qWeirClause.LWeirCase, nameof(QWeirClauseCase)))
            {
                OnPropertyChanged(nameof(QWeirCaseLabel));
                OnPropertyChanged(nameof(QWeirCaseTip));
            }
            QWeirAndState = qWeirClause.LWeirJoin != LWeirJoin.LWeirJoinDisjunction;
            QWeirOrState = qWeirClause.LWeirJoin == LWeirJoin.LWeirJoinDisjunction;
        }
        finally { _qWeirSyncFlag = false; }
    }

    private static string QWeirEchoResolve(string qWeirValue, string qWeirWording) =>
        qWeirWording.Trim() == qWeirValue ? qWeirWording : qWeirValue;
}

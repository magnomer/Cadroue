using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QFlowEntrance : ObservableObject
{
    private const double QFlowHeightOrigin = 280d;
    private const double QFlowHeightMinimum = 180d;

    private readonly LEpisodeEntrance _lFlowEpisode;
    private readonly LTurntableEntrance _lFlowTurntable;
    private readonly Func<string, string> _qFlowPhrase;
    private readonly Dictionary<string, string> _qFlowNoticeMap = [];
    private ulong _qFlowTab;
    private bool _qFlowSection = true;
    private bool _qFlowOpenFlag;
    private bool _qFlowDetachment;
    private Func<double>? _qFlowHeightReader;
    private Func<double>? _qFlowMinimumReader;

    [ObservableProperty] private double _qFlowBandHeight = QFlowHeightOrigin;
    [ObservableProperty] private string _qFlowNoticeWording = string.Empty;
    [ObservableProperty] private string _qFlowDividerName = string.Empty;
    [ObservableProperty] private bool _qFlowSectionAccess;

    public IRelayCommand QFlowAddAction { get; }
    public IRelayCommand QFlowRemoveAction { get; }
    public IRelayCommand QFlowStartAction { get; }
    public IRelayCommand QFlowEndAction { get; }
    public IRelayCommand QFlowDivideAction { get; }

    public event Action<ulong>? QFlowEntranceAlteration;

    private QFlowEntrance(
        LEpisodeEntrance lEpisode, LTurntableEntrance lFlowTurntable, Func<string, string> lFlowPhrase)
    {
        (_lFlowEpisode, _lFlowTurntable, _qFlowPhrase) = (lEpisode, lFlowTurntable, lFlowPhrase);
        QFlowAddAction = new RelayCommand(
            () => _ = QFlowReplyApply(_lFlowEpisode.LEpisodeMomentAdd(_qFlowTab, QFlowMomentRead())));
        QFlowRemoveAction = new RelayCommand(
            () => _ = QFlowReplyApply(_lFlowEpisode.LEpisodeSelectionRemove(
                _qFlowTab, _lFlowEpisode.LEpisodeEntranceRead(_qFlowTab).LEpisodeSelection)));
        QFlowStartAction = new RelayCommand(
            () => _ = QFlowReplyApply(_lFlowEpisode.LEpisodeOriginSet(_qFlowTab, QFlowMomentRead())));
        QFlowEndAction = new RelayCommand(
            () => _ = QFlowReplyApply(_lFlowEpisode.LEpisodeEndSet(_qFlowTab, QFlowMomentRead())));
        QFlowDivideAction = new RelayCommand(
            () => _ = QFlowReplyApply(_lFlowEpisode.LEpisodeMomentDivide(_qFlowTab, QFlowMomentRead())));
    }

    public static QFlowEntrance QFlowEntranceCreate(
        LEpisodeEntrance lEpisode, LTurntableEntrance lFlowTurntable, Func<string, string> lFlowPhrase) =>
        new(lEpisode, lFlowTurntable, lFlowPhrase);

    public void QFlowEntranceOpen()
    {
        if (_qFlowDetachment || _qFlowOpenFlag) { return; }
        _qFlowOpenFlag = true;
        QFlowDividerName = _qFlowPhrase("Terms.Timeline");
        QFlowEntranceDraw(0UL, false);
    }

    public void QFlowEntranceClose()
    {
        if (_qFlowDetachment) { return; }
        _qFlowDetachment = true;
        _qFlowOpenFlag = false;
        _qFlowTab = 0UL;
        QFlowSectionAccess = false;
        _qFlowNoticeMap.Clear();
        QFlowNoticeWording = string.Empty;
    }

    public void QFlowSectionSet(bool lFlowSection) => _qFlowSection = lFlowSection;

    public void QFlowSelectionDraw(LFootageReading lFlowFootage) =>
        QFlowEntranceDraw(lFlowFootage.LFootageOpening, lFlowFootage.LFootageOpening != 0
            && lFlowFootage.LFootageDuration > TimeSpan.Zero);

    public void QFlowEntranceDraw(ulong lFlowTab, bool lFlowState)
    {
        if (!_qFlowOpenFlag) { return; }
        _qFlowTab = lFlowTab;
        QFlowSectionAccess = lFlowState;
    }

    public void QFlowNoticeSet(string lFlowSource, string? lFlowMessage)
    {
        if (!_qFlowOpenFlag) { return; }
        _ = _qFlowNoticeMap.Remove(lFlowSource);
        if (!string.IsNullOrEmpty(lFlowMessage))
            _qFlowNoticeMap.Add(lFlowSource, lFlowMessage);
        QFlowNoticeWording = string.Join(" · ", _qFlowNoticeMap.Values);
    }

    public void QFlowHostAttach(Func<double> lFlowHeightReader, Func<double> lFlowMinimumReader) =>
        (_qFlowHeightReader, _qFlowMinimumReader) = (lFlowHeightReader, lFlowMinimumReader);

    public void QFlowHostDetach() => (_qFlowHeightReader, _qFlowMinimumReader) = (null, null);

    public static void QFlowHeightAdjust(object? lFlowContext, QFlowSizing lFlowSizing)
    {
        if (lFlowContext is QFlowEntrance lFlowTarget) { lFlowTarget.QFlowHeightAdjust(lFlowSizing); }
    }

    public static void QFlowDividerHandle(
        object? lFlowContext, string lFlowKey, double lFlowSpan, double lFlowBandHeight, Action lFlowCompletion)
    {
        if (lFlowContext is not QFlowEntrance lFlowTarget) { return; }
        bool lFlowAscent = string.Equals(lFlowKey, "Up", StringComparison.Ordinal);
        bool lFlowDescent = string.Equals(lFlowKey, "Down", StringComparison.Ordinal);
        if (!lFlowAscent && !lFlowDescent) { return; }
        lFlowTarget.QFlowHeightAdjust(new QFlowSizing(lFlowAscent ? -lFlowSpan : lFlowSpan, lFlowBandHeight));
        lFlowCompletion();
    }

    public static void QFlowNoticeRun(object? lFlowContext, bool lFlowListener, Action lFlowAction)
    {
        if (lFlowContext is QFlowEntrance lFlowTarget && lFlowListener && lFlowTarget.QFlowNoticeWording.Length > 0)
        { lFlowAction(); }
    }

    private void QFlowHeightAdjust(QFlowSizing lFlowSizing)
    {
        double lFlowHostHeight = _qFlowHeightReader?.Invoke() ?? 0d;
        double lFlowHostMinimum = _qFlowMinimumReader?.Invoke() ?? 0d;
        double lFlowLimit = Math.Max(QFlowHeightMinimum, Math.Max(QFlowHeightOrigin,
            lFlowSizing.QFlowBandHeight + Math.Max(0d, lFlowHostHeight - lFlowHostMinimum)));
        QFlowBandHeight = Math.Clamp(QFlowBandHeight - lFlowSizing.QFlowDelta, QFlowHeightMinimum, lFlowLimit);
    }

    public bool QFlowEntranceAdd() =>
        QFlowActiveRun(() => _lFlowEpisode.LEpisodeMomentAdd(_qFlowTab, QFlowMomentRead()));

    public bool QFlowEntranceRemove() =>
        QFlowActiveRun(() => _lFlowEpisode.LEpisodeSelectionRemove(
            _qFlowTab, _lFlowEpisode.LEpisodeEntranceRead(_qFlowTab).LEpisodeSelection));

    public bool QFlowEntranceStart() =>
        QFlowActiveRun(() => _lFlowEpisode.LEpisodeOriginSet(_qFlowTab, QFlowMomentRead()));

    public bool QFlowEndSet() =>
        QFlowActiveRun(() => _lFlowEpisode.LEpisodeEndSet(_qFlowTab, QFlowMomentRead()));

    public bool QFlowEntranceDivide() =>
        QFlowActiveRun(() => _lFlowEpisode.LEpisodeMomentDivide(_qFlowTab, QFlowMomentRead()));

    public bool QFlowEntranceUndo()
    {
        if (!QFlowActiveCheck()) { return false; }
        if (!_lFlowEpisode.LEpisodeEntranceRead(_qFlowTab).LEpisodeUndoAvailability)
        { QFlowNoticeShow(_qFlowPhrase("Flow.Section.UndoNothing")); return true; }
        _ = QFlowReplyApply(_lFlowEpisode.LEpisodeEditUndo(_qFlowTab));
        return true;
    }

    public bool QFlowEntranceRedo()
    {
        if (!QFlowActiveCheck()) { return false; }
        if (!_lFlowEpisode.LEpisodeEntranceRead(_qFlowTab).LEpisodeRedoAvailability)
        { QFlowNoticeShow(_qFlowPhrase("Flow.Section.RedoNothing")); return true; }
        _ = QFlowReplyApply(_lFlowEpisode.LEpisodeEditRedo(_qFlowTab));
        return true;
    }

    private bool QFlowActiveRun(Func<LEpisodeEditReply> lFlowAction)
    {
        if (!QFlowActiveCheck()) { return false; }
        _ = QFlowReplyApply(lFlowAction());
        return true;
    }

    private TimeSpan QFlowMomentRead() =>
        _lFlowTurntable.LTurntableEntranceRead(LTurntableSlot.LTurntableSlotStage)?.LTurntableReadingPosition
        ?? TimeSpan.Zero;

    private bool QFlowActiveCheck() =>
        _qFlowOpenFlag && _qFlowTab != 0 && QFlowSectionAccess && _qFlowSection;

    private void QFlowNoticeShow(string? lFlowMessage) =>
        QFlowNoticeSet(nameof(QFlowEntrance), lFlowMessage);

    private bool QFlowReplyApply(LEpisodeEditReply lFlowReply)
    {
        if (lFlowReply.LEpisodeEditStanding == LEpisodeVerdict.LEpisodeAcceptance)
        {
            QFlowNoticeShow(string.Empty);
            QFlowEntranceAlteration?.Invoke(_qFlowTab);
            return true;
        }

        QFlowNoticeShow(_qFlowPhrase(lFlowReply.LEpisodeEditStanding switch
        {
            LEpisodeVerdict.LEpisodeReasonRestriction => "Flow.Section.Locked",
            LEpisodeVerdict.LEpisodeReasonUnavailability => "Flow.Section.Unloaded",
            LEpisodeVerdict.LEpisodeReasonAbsence => "Flow.Section.Missing",
            LEpisodeVerdict.LEpisodeReasonMoment => "Flow.Section.Moment",
            LEpisodeVerdict.LEpisodeReasonClosure => "Flow.Section.Closed",
            LEpisodeVerdict.LEpisodeReasonStaleness => "Flow.Section.Stale",
            LEpisodeVerdict.LEpisodeReasonOrder => "Flow.Section.Order",
            LEpisodeVerdict.LEpisodeReasonDuration => "Flow.Section.Duration",
            LEpisodeVerdict.LEpisodeReasonOverlap => "Flow.Section.Overlap",
            LEpisodeVerdict.LEpisodeReasonCeiling => "Flow.Section.Ceiling",
            LEpisodeVerdict.LEpisodeReasonRevision => "Flow.Section.Revision",
            LEpisodeVerdict.LEpisodeReasonIdentifier => "Flow.Section.Identity",
            _ => "Flow.Section.Refused",
        }));
        return false;
    }
}

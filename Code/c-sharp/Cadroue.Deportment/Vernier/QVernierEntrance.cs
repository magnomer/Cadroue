using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QVernierEntrance : ObservableObject
{
    private static readonly TimeSpan QVernierTickInterval = TimeSpan.FromMilliseconds(100);
    private readonly LTimecodeEntrance _lTimecodeEntrance;
    private readonly LNumeralEntrance _lVernierNumeral;
    private readonly LTurntableEntrance _lVernierTurntable;
    private readonly LClockEntrance _lVernierClock;
    private readonly LEpisodeEntrance? _lVernierEpisode;
    private readonly LMilestoneEntrance? _lVernierMilestone;
    private readonly QSeismographEntrance? _qVernierSeismograph;
    private readonly Func<string, string>? _qVernierPhrase;
    private Action? _qVernierTimer, _qVernierResumeTimer;
    private bool _qVernierOpenFlag, _qVernierDragMode, _qVernierResumeFlag;
    private bool? _qVernierDragTarget;
    private string _qVernierWheelMode = "seek", _qVernierOrder = "map_first";
    private uint _qVernierFramePixels = 8, _qVernierFrameDelay = 250;
    private TimeSpan _qVernierDuration, _qVernierOrigin, _qVernierLimit, _qVernierCursor;
    private Guid _qVernierTab;
    private ulong _qVernierOpening;
    private IReadOnlyList<string> _qVernierPalette = [];

    [ObservableProperty] private QVernierCaption _qVernierCaption;
    [ObservableProperty] private string _qVernierZeroValue = string.Empty;
    [ObservableProperty] private string _qVernierSpanValue = string.Empty;
    [ObservableProperty] private string _qVernierOriginValue = string.Empty;
    [ObservableProperty] private string _qVernierLimitValue = string.Empty;
    [ObservableProperty] private bool _qVernierZoomState;
    [ObservableProperty] private int _qVernierMapRow = 1;
    [ObservableProperty] private int _qVernierScopeRow = 3;

    private QVernierEntrance(
        LTimecodeEntrance lTimecodeEntrance, LNumeralEntrance lNumeral, LTurntableEntrance lVernierTurntable,
        LClockEntrance lVernierClock, LEpisodeEntrance? lEpisode, LMilestoneEntrance? lMilestone,
        QSeismographEntrance? qSeismograph, QVernierCaption lVernierCaption,
        Func<string, string>? lVernierPhrase)
    {
        (_lTimecodeEntrance, _lVernierNumeral, _lVernierTurntable, _lVernierClock, _lVernierEpisode,
            _lVernierMilestone, _qVernierSeismograph, _qVernierCaption, _qVernierPhrase) =
            (lTimecodeEntrance, lNumeral, lVernierTurntable, lVernierClock, lEpisode,
                lMilestone, qSeismograph, lVernierCaption, lVernierPhrase);
        QVernierInAction = new RelayCommand(() => _ = QVernierZoomApply(1));
        QVernierOutAction = new RelayCommand(() => _ = QVernierZoomApply(-1));
    }

    public QVernierMapState QVernierMap { get; } = new();
    public QVernierRulerState QVernierRuler { get; } = new();
    public IRelayCommand QVernierInAction { get; }
    public IRelayCommand QVernierOutAction { get; }

    public event Action<int>? QVernierVolumeAlteration;
    public event Action<bool>? QVernierDragAlteration;
    public event Action<string?>? QVernierNoticeAlteration;

    public static QVernierEntrance QVernierEntranceCreate(
        LTimecodeEntrance lTimecodeEntrance, LNumeralEntrance lNumeral, LTurntableEntrance lVernierTurntable,
        LClockEntrance lVernierClock, LEpisodeEntrance? lEpisode = null, LMilestoneEntrance? lMilestone = null,
        QSeismographEntrance? qSeismograph = null,
        QVernierCaption? lVernierCaption = null, Func<string, string>? lVernierPhrase = null) =>
        new(lTimecodeEntrance, lNumeral, lVernierTurntable, lVernierClock, lEpisode, lMilestone, qSeismograph,
            lVernierCaption ?? new QVernierCaption(), lVernierPhrase);

    public void QVernierEntranceOpen()
    {
        if (_qVernierOpenFlag) { return; }
        _qVernierOpenFlag = true;
        if (_qVernierSeismograph is not null)
            _qVernierSeismograph.QSeismographAlteration += QVernierEntranceUpdate;
        QVernierOrderApply(_qVernierOrder);
        if (_qVernierPhrase is { } lVernierPhrase)
            QVernierCaption = QVernierCanvas.QVernierCaptionBuild(lVernierPhrase);
        QVernierTimerStart();
        QVernierEntranceUpdate();
    }

    public void QVernierEntranceClose()
    {
        if (!_qVernierOpenFlag) { return; }
        _qVernierOpenFlag = false;
        _qVernierDragTarget = null;
        _qVernierResumeFlag = false;
        QVernierTimerClear();
        QVernierResumeClear();
        if (_qVernierSeismograph is not null)
            _qVernierSeismograph.QSeismographAlteration -= QVernierEntranceUpdate;
        QVernierNoticeShow(null);
    }

    public void QVernierOptionApply(
        string lVernierWheelMode, bool lVernierDragMode, string lVernierOrder,
        uint lVernierFramePixels, uint lVernierFrameDelay)
    {
        (_qVernierWheelMode, _qVernierDragMode, _qVernierOrder, _qVernierFramePixels, _qVernierFrameDelay) =
            (lVernierWheelMode, lVernierDragMode, lVernierOrder, lVernierFramePixels, lVernierFrameDelay);
        QVernierOrderApply(_qVernierOrder);
        QVernierEntranceUpdate();
    }

    public void QVernierPaletteApply(IReadOnlyList<string> lVernierPalette)
    { _qVernierPalette = lVernierPalette; QVernierEntranceUpdate(); }

    public static void QVernierMapSet(object? lVernierContext, double lVernierWidth, double lVernierHeight)
    {
        if (lVernierContext is not QVernierEntrance lVernierTarget
            || (lVernierTarget.QVernierMap.QVernierWidth == lVernierWidth
                && lVernierTarget.QVernierMap.QVernierHeight == lVernierHeight)) { return; }
        (lVernierTarget.QVernierMap.QVernierWidth, lVernierTarget.QVernierMap.QVernierHeight) =
            (lVernierWidth, lVernierHeight);
        lVernierTarget.QVernierEntranceUpdate();
    }

    public static void QVernierRulerSet(object? lVernierContext, double lVernierWidth, double lVernierHeight)
    {
        if (lVernierContext is not QVernierEntrance lVernierTarget
            || (lVernierTarget.QVernierRuler.QVernierWidth == lVernierWidth
                && lVernierTarget.QVernierRuler.QVernierHeight == lVernierHeight)) { return; }
        (lVernierTarget.QVernierRuler.QVernierWidth, lVernierTarget.QVernierRuler.QVernierHeight) =
            (lVernierWidth, lVernierHeight);
        lVernierTarget.QVernierEntranceUpdate();
    }

    public static void QVernierWheelHandle(object? lVernierContext, int lVernierDelta, Action lVernierHandleAction)
    {
        if (lVernierContext is not QVernierEntrance lVernierTarget || lVernierDelta == 0) { return; }
        int lVernierNotch = lVernierDelta / 120;
        if (lVernierNotch == 0) { lVernierNotch = Math.Sign(lVernierDelta); }
        if (string.Equals(lVernierTarget._qVernierWheelMode, "zoom", StringComparison.OrdinalIgnoreCase))
            _ = lVernierTarget.QVernierZoomApply(lVernierNotch);
        else if (string.Equals(lVernierTarget._qVernierWheelMode, "volume", StringComparison.OrdinalIgnoreCase))
            lVernierTarget.QVernierVolumeAlteration?.Invoke(lVernierNotch);
        else
            lVernierTarget.QVernierWheelSeek(lVernierNotch);
        lVernierHandleAction();
    }

    public static void QVernierDragStart(
        object? lVernierContext, bool lVernierMap, double lVernierAbscissa, Func<bool> lVernierCapture)
    {
        if (lVernierContext is not QVernierEntrance lVernierTarget) { return; }
        double lVernierWidth = lVernierMap
            ? lVernierTarget.QVernierMap.QVernierWidth : lVernierTarget.QVernierRuler.QVernierWidth;
        if (lVernierTarget._qVernierDragTarget is not null || lVernierWidth <= 0d) { return; }
        lVernierTarget._qVernierDragTarget = lVernierMap;
        lVernierTarget.QVernierResumeClear();
        lVernierTarget._qVernierResumeFlag = true;
        if (lVernierTarget._qVernierDragMode) { lVernierTarget.QVernierDragAlteration?.Invoke(true); }
        lVernierTarget.QVernierGestureSend(lVernierMap, lVernierWidth, lVernierAbscissa, false);
        if (!lVernierCapture())
            lVernierTarget.QVernierDragRun(lVernierMap, lVernierAbscissa, true);
    }

    public static void QVernierDragMove(object? lVernierContext, bool lVernierMap, double lVernierAbscissa)
    {
        if (lVernierContext is QVernierEntrance lVernierTarget)
        { lVernierTarget.QVernierDragRun(lVernierMap, lVernierAbscissa, false); }
    }

    public static void QVernierDragFinish(object? lVernierContext, bool lVernierMap, double lVernierAbscissa)
    {
        if (lVernierContext is QVernierEntrance lVernierTarget)
        { lVernierTarget.QVernierDragRun(lVernierMap, lVernierAbscissa, true); }
    }

    internal void QVernierEntranceSync(
        Guid lVernierTab, ulong lVernierOpening, TimeSpan lVernierDuration, LEpisodeView? lVernierEpisode)
    {
        if (_qVernierOpening != lVernierOpening || _qVernierTab != lVernierTab
            || _qVernierDuration != lVernierDuration)
        {
            (_qVernierTab, _qVernierOpening, _qVernierDuration) = (lVernierTab, lVernierOpening, lVernierDuration);
            (_qVernierOrigin, _qVernierLimit, _qVernierCursor) = (TimeSpan.Zero, lVernierDuration, TimeSpan.Zero);
            QVernierNoticeShow(null);
        }

        _qVernierSeismograph?.QSeismographEntranceSelect(lVernierTab, lSeismographNoticeFlag: false);
        QVernierEntranceDraw(lVernierEpisode);
    }

    public void QVernierEntranceUpdate() => QVernierEntranceDraw(null);

    internal void QVernierSectionDraw(ulong lVernierOpening, LEpisodeView lVernierEpisode)
    {
        if (lVernierOpening == _qVernierOpening) { QVernierEntranceDraw(lVernierEpisode); }
    }

    private void QVernierEntranceDraw(LEpisodeView? lVernierEpisode)
    {
        if (!_qVernierOpenFlag) { return; }
        bool lVernierState = _qVernierDuration > TimeSpan.Zero;
        bool lVernierWaveFlag = lVernierState && _qVernierSeismograph?.QSeismographStateRead(_qVernierTab)
            == LSeismographToggleState.LSeismographToggleActivity;
        lVernierEpisode = lVernierState && _qVernierOpening != 0
            ? lVernierEpisode ?? _lVernierEpisode?.LEpisodeEntranceRead(_qVernierOpening) : null;
        (QVernierZeroValue, QVernierSpanValue, QVernierOriginValue, QVernierLimitValue, QVernierZoomState) = (
            lVernierState ? QVernierTimeFormat(TimeSpan.Zero) : string.Empty,
            lVernierState ? QVernierTimeFormat(_qVernierDuration) : string.Empty,
            lVernierState ? QVernierTimeFormat(_qVernierOrigin) : string.Empty,
            lVernierState ? QVernierTimeFormat(_qVernierLimit) : string.Empty,
            lVernierState);
        (IReadOnlyList<TimeSpan> lVernierNotches,
            IReadOnlyList<LMilestoneRange> lVernierMapCoverage,
            IReadOnlyList<LMilestoneRange> lVernierRulerCoverage) = lVernierState
                ? QVernierBoundsRead() : ([], [], []);
        QVernierCanvas.QVernierCanvasApply(
            QVernierMap, QVernierRuler,
            _qVernierDuration, _qVernierOrigin, _qVernierLimit, _qVernierCursor,
            lVernierEpisode?.LEpisodeSections ?? [], lVernierEpisode?.LEpisodeSelection ?? [],
            lVernierNotches, lVernierMapCoverage, lVernierRulerCoverage, _qVernierFramePixels,
            (lVernierOrigin, lVernierEnd, lVernierWidth, lVernierTop, lVernierHeight) =>
                lVernierWaveFlag
                    ? QVernierWaveRead(
                        _qVernierTab, lVernierOrigin, lVernierEnd, lVernierWidth, lVernierTop, lVernierHeight)
                    : [],
            QVernierTimeFormat, QSeismographEntrance.QSeismographWaveFormat, _qVernierPalette);
    }

    public bool QVernierZoomApply(int lVernierScale)
    {
        if (_qVernierDuration <= TimeSpan.Zero) { return false; }
        QVernierRangeApply(_lTimecodeEntrance.LTimecodeMomentRead(_qVernierOrigin, _qVernierLimit, 0.5),
            lVernierScale);
        return true;
    }

    private void QVernierOrderApply(string lVernierOrder) =>
        (QVernierMapRow, QVernierScopeRow) = string.Equals(
            lVernierOrder, "viewfinder_first", StringComparison.OrdinalIgnoreCase) ? (3, 1) : (1, 3);

    private void QVernierNoticeShow(string? lVernierMessage) => QVernierNoticeAlteration?.Invoke(lVernierMessage);

    private IReadOnlyList<LSkylinePoint> QVernierWaveRead(
        Guid lVernierTab, TimeSpan lVernierOrigin, TimeSpan lVernierEnd,
        double lVernierWidth, double lVernierTop, double lVernierHeight) =>
        _qVernierSeismograph?.QSeismographEntranceRead(
            lVernierTab, lVernierOrigin, lVernierEnd, lVernierWidth, lVernierTop, lVernierHeight)
            .QSeismographTracePoints ?? [];

    private string QVernierTimeFormat(TimeSpan lVernierTime) =>
        _lVernierNumeral.LNumeralEntranceFormat(new LNumeralSpan(lVernierTime, LNumeralClock.LNumeralDuration));

    private void QVernierWheelSeek(int lVernierNotch)
    {
        if (_qVernierDuration <= TimeSpan.Zero) { return; }
        TimeSpan lVernierTarget = _qVernierCursor + TimeSpan.FromSeconds(5d * lVernierNotch);
        QVernierSeek(lVernierTarget < TimeSpan.Zero ? TimeSpan.Zero
            : lVernierTarget > _qVernierDuration ? _qVernierDuration : lVernierTarget, true);
    }

    private void QVernierDragRun(bool lVernierMap, double lVernierAbscissa, bool lVernierCompletion)
    {
        if (_qVernierDragTarget != lVernierMap) { return; }
        if (lVernierCompletion) { _qVernierDragTarget = null; }
        double lVernierWidth = lVernierMap ? QVernierMap.QVernierWidth : QVernierRuler.QVernierWidth;
        QVernierGestureSend(lVernierMap, lVernierWidth, lVernierAbscissa, lVernierCompletion);
        if (lVernierCompletion && _qVernierDragMode) { QVernierDragAlteration?.Invoke(false); }
        if (lVernierCompletion) { QVernierResumeStart(); }
    }

    private void QVernierGestureSend(
        bool lVernierMap, double lVernierWidth, double lVernierOffset, bool lVernierCompletion)
    {
        if (_lTimecodeEntrance.LTimecodeEntranceMeasure(
            new LTimecodeSurface(lVernierOffset, lVernierWidth)) is LTimecodePlacementRatio lVernierRatio)
        { QVernierPositionSet(new QVernierGesture(lVernierRatio.LTimecodeRatio, lVernierMap, lVernierCompletion)); }
    }

    private void QVernierTimerStart()
    {
        QVernierTimerClear();
        if (!_qVernierOpenFlag) { return; }
        _qVernierTimer = _lVernierClock.LClockEntranceStart(new LClockSpan(QVernierTickInterval), QVernierTimerHandle);
    }

    private void QVernierTimerClear() { _qVernierTimer?.Invoke(); _qVernierTimer = null; }

    private void QVernierResumeStart()
    {
        QVernierResumeClear();
        if (_qVernierFrameDelay == 0) { _qVernierResumeFlag = false; QVernierEntranceUpdate(); return; }
        _qVernierResumeFlag = true;
        _qVernierResumeTimer = _lVernierClock.LClockEntranceStart(
            new LClockSpan(TimeSpan.FromMilliseconds(_qVernierFrameDelay)), QVernierResumeTick);
    }

    private void QVernierResumeClear() { _qVernierResumeTimer?.Invoke(); _qVernierResumeTimer = null; }

    private void QVernierResumeTick()
    { _qVernierResumeTimer = null; _qVernierResumeFlag = false; QVernierEntranceUpdate(); }

    private void QVernierTimerHandle()
    {
        _qVernierTimer = null;
        if (!_qVernierOpenFlag) { return; }
        QVernierTimerStart();
        if (_qVernierDragTarget is not null || _qVernierDuration <= TimeSpan.Zero) { return; }
        if (_lVernierTurntable.LTurntableEntranceRead(LTurntableSlot.LTurntableSlotStage)
            is not { } lVernierReading) { return; }
        if (lVernierReading.LTurntableReadingPosition == _qVernierCursor) { return; }
        _qVernierCursor = lVernierReading.LTurntableReadingPosition;
        QVernierCursorDraw();
    }

    private void QVernierCursorDraw() =>
        QVernierCanvas.QVernierCursorApply(
            QVernierMap, QVernierRuler,
            _qVernierDuration, _qVernierOrigin, _qVernierLimit, _qVernierCursor, QVernierTimeFormat);

    private (IReadOnlyList<TimeSpan>, IReadOnlyList<LMilestoneRange>, IReadOnlyList<LMilestoneRange>)
        QVernierBoundsRead()
    {
        if (_lVernierMilestone is null || _qVernierTab == Guid.Empty)
            return ([], [], []);
        LMilestoneReading lVernierMapReading = _lVernierMilestone.LMilestoneBoundsRead(
            _qVernierTab, TimeSpan.Zero, _qVernierDuration, true);
        LMilestoneReading lVernierRulerReading = _qVernierLimit > _qVernierOrigin
            ? _lVernierMilestone.LMilestoneBoundsRead(_qVernierTab, _qVernierOrigin, _qVernierLimit, false)
            : new([], []);
        return (
            _qVernierResumeFlag ? [] : lVernierRulerReading.LMilestoneAnchors,
            lVernierMapReading.LMilestoneCoverage,
            lVernierRulerReading.LMilestoneCoverage);
    }

    private void QVernierRangeApply(TimeSpan lVernierCenter, int lVernierScale)
    {
        (_qVernierOrigin, _qVernierLimit) = _lTimecodeEntrance.LTimecodeRangeRead(
            _qVernierDuration, lVernierCenter, _qVernierLimit - _qVernierOrigin, lVernierScale);
        QVernierResumeStart();
        if (_qVernierFrameDelay > 0) { QVernierEntranceUpdate(); }
    }

    private void QVernierPositionSet(QVernierGesture lVernierGesture)
    {
        if (_qVernierDuration <= TimeSpan.Zero) { return; }
        QVernierSeek(_lTimecodeEntrance.LTimecodeMomentRead(
            lVernierGesture.QVernierGestureMap ? TimeSpan.Zero : _qVernierOrigin,
            lVernierGesture.QVernierGestureMap ? _qVernierDuration : _qVernierLimit,
            lVernierGesture.QVernierGestureRatio), lVernierGesture.QVernierGestureCompletion);
    }

    private void QVernierSeek(TimeSpan lVernierMoment, bool lVernierCompletion)
    {
        LTurntableVerdict lVernierVerdict = _lVernierTurntable.LTurntableEntranceSeek(
            LTurntableSlot.LTurntableSlotStage, lVernierMoment, lVernierCompletion
                ? LTurntablePosition.LTurntablePositionPrecision : LTurntablePosition.LTurntablePositionDrag);
        if (lVernierVerdict == LTurntableVerdict.LTurntableAcceptance)
        { _qVernierCursor = lVernierMoment; QVernierCursorDraw(); }
        QVernierNoticeShow(lVernierVerdict == LTurntableVerdict.LTurntableAcceptance
            ? null : _qVernierPhrase?.Invoke("Flow.Text.Refused"));
    }
}

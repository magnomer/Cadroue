using System.Globalization;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QSpyglassEntrance : ObservableObject
{
    private readonly QCasementEntrance _qSpyglassCasement;
    private readonly LSeismographEntrance? _lSpyglassSeismograph;
    private readonly LSkylineEntrance? _lSpyglassSkyline;
    private readonly LTurntableEntrance _lSpyglassTurntable;
    private readonly QCompassEntrance _qSpyglassCompass;
    private readonly LTimecodeEntrance _lTimecodeEntrance = LTimecodeEntrance.LTimecodeEntranceCreate();
    private SynchronizationContext? _qSpyglassContext;
    private Guid _qSpyglassTab;
    private TimeSpan _qSpyglassDuration;
    private double _qSpyglassOrigin;
    private double _qSpyglassScale = 1d;
    private double _qSpyglassWidth;
    private double _qSpyglassHeight;
    private bool _qSpyglassScrubbing, _qSpyglassOpenFlag, _qSpyglassDetachment;

    [ObservableProperty] private QSpyglassCaption _qSpyglassCaption;
    [ObservableProperty] private string _qSpyglassBeforeWave = string.Empty;
    [ObservableProperty] private string _qSpyglassAfterWave = string.Empty;
    [ObservableProperty] private bool _qSpyglassBeforePresence;
    [ObservableProperty] private bool _qSpyglassAfterPresence;
    [ObservableProperty] private string _qSpyglassBeforeStatus = string.Empty;
    [ObservableProperty] private string _qSpyglassAfterStatus = string.Empty;
    [ObservableProperty] private bool _qSpyglassHeadPresence;
    [ObservableProperty] private double _qSpyglassHeadAbscissa;
    [ObservableProperty] private bool _qSpyglassAbility;
    [ObservableProperty] private bool _qSpyglassBypassState = true;
    [ObservableProperty] private bool _qSpyglassTreatedState;
    [ObservableProperty] private string _qSpyglassBeforeTip = string.Empty;
    [ObservableProperty] private string _qSpyglassAfterTip = string.Empty;
    [ObservableProperty] private double _qSpyglassScrollLimit;
    [ObservableProperty] private double _qSpyglassScrollWidth = 1d;
    [ObservableProperty] private bool _qSpyglassIncreaseState;
    [ObservableProperty] private bool _qSpyglassDecreaseState;
    [ObservableProperty] private bool _qSpyglassPlaying;
    [ObservableProperty] private string _qSpyglassPlayLabel = string.Empty;

    private QSpyglassEntrance(
        QCasementEntrance lCasement,
        LSeismographEntrance? lSeismograph,
        LSkylineEntrance? lSkyline,
        LTurntableEntrance lTurntable,
        QCompassEntrance qCompass,
        QSpyglassCaption lSpyglassCaption)
    {
        (_qSpyglassCasement, _lSpyglassSeismograph, _lSpyglassSkyline, _lSpyglassTurntable, _qSpyglassCompass,
            _qSpyglassCaption) =
            (lCasement, lSeismograph, lSkyline, lTurntable, qCompass, lSpyglassCaption);
        QSpyglassCloseAction = new RelayCommand(
            () => _qSpyglassCasement.QCasementEntranceClose(QCasementKind.QCasementMonitorFrame));
        QSpyglassIncreaseAction = new RelayCommand(() => QSpyglassScaleApply(true));
        QSpyglassDecreaseAction = new RelayCommand(() => QSpyglassScaleApply(false));
        QSpyglassPlayAction = new RelayCommand(_qSpyglassCompass.QCompassEntranceToggle);
        QSpyglassBeforeAction = new RelayCommand(
            () => QSpyglassBypassApply(LTurntableBypass.LTurntableBypassSource));
        QSpyglassAfterAction = new RelayCommand(
            () => QSpyglassBypassApply(LTurntableBypass.LTurntableBypassFiltration));
    }

    public double QSpyglassScrollOrigin
    {
        get => _qSpyglassOrigin;
        set
        {
            if (SetProperty(ref _qSpyglassOrigin, value))
            {
                QSpyglassEntranceUpdate();
            }
        }
    }

    public IRelayCommand QSpyglassCloseAction { get; }
    public IRelayCommand QSpyglassIncreaseAction { get; }
    public IRelayCommand QSpyglassDecreaseAction { get; }
    public IRelayCommand QSpyglassPlayAction { get; }
    public IRelayCommand QSpyglassBeforeAction { get; }
    public IRelayCommand QSpyglassAfterAction { get; }

    public static QSpyglassEntrance QSpyglassEntranceCreate(
        QCasementEntrance lCasement,
        LTurntableEntrance lTurntable,
        QCompassEntrance qCompass,
        LSeismographEntrance? lSeismograph = null,
        LSkylineEntrance? lSkyline = null,
        QSpyglassCaption? lSpyglassCaption = null) =>
        new(lCasement, lSeismograph, lSkyline, lTurntable, qCompass, lSpyglassCaption ?? new QSpyglassCaption());

    public void QSpyglassEntranceSelect(Guid lSpyglassTab, TimeSpan lSpyglassDuration)
    {
        bool lSpyglassRevision = _qSpyglassTab != lSpyglassTab || _qSpyglassDuration != lSpyglassDuration;
        if (lSpyglassRevision)
        {
            (_qSpyglassOrigin, _qSpyglassScale) = (0d, 1d);
        }

        (_qSpyglassTab, _qSpyglassDuration) = (lSpyglassTab, lSpyglassDuration);
        if (_qSpyglassOpenFlag && lSpyglassRevision
            && _qSpyglassTab != Guid.Empty && _qSpyglassDuration > TimeSpan.Zero)
        {
            _ = _lSpyglassSeismograph?.LSeismographEntranceStart(
                _qSpyglassTab, LSeismographLane.LSeismographTreatedLane);
        }

        QSpyglassEntranceUpdate();
    }

    public void QSpyglassEntranceShow()
    {
        if (_qSpyglassDetachment) { return; }
        _qSpyglassContext = SynchronizationContext.Current;
        if (!_qSpyglassCasement.QCasementEntranceShow(
            QCasementKind.QCasementMonitorFrame,
            this,
            new QCasementOption(
                QCasementTintState: true,
                QCasementPlacementTarget: LCellarWindow.LCellarAudioFrame,
                QCasementCenterState: true,
                QCasementCloseHandler: QSpyglassFrameClose)))
        {
            return;
        }

        _qSpyglassOpenFlag = true;
        _qSpyglassCompass.QCompassPlaybackAlteration += QSpyglassPlaybackDraw;
        _lSpyglassTurntable.LTurntableEntranceAlteration += QSpyglassTurnHandle;
        if (_qSpyglassTab != Guid.Empty && _qSpyglassDuration > TimeSpan.Zero)
        {
            _ = _lSpyglassSeismograph?.LSeismographEntranceStart(
                _qSpyglassTab, LSeismographLane.LSeismographTreatedLane);
        }

        QSpyglassPlaybackDraw();
        QSpyglassEntranceUpdate();
    }

    public void QSpyglassEntranceClose()
    {
        if (_qSpyglassDetachment) { return; }
        _qSpyglassDetachment = true;
        _qSpyglassCasement.QCasementEntranceClose(QCasementKind.QCasementMonitorFrame);
        QSpyglassFrameClose();
    }

    public static void QSpyglassSizeSet(object? lSpyglassContext, double lSpyglassWidth, double lSpyglassHeight)
    {
        if (lSpyglassContext is not QSpyglassEntrance lSpyglassTarget
            || (lSpyglassTarget._qSpyglassWidth == lSpyglassWidth
                && lSpyglassTarget._qSpyglassHeight == lSpyglassHeight))
        { return; }
        (lSpyglassTarget._qSpyglassWidth, lSpyglassTarget._qSpyglassHeight) = (lSpyglassWidth, lSpyglassHeight);
        lSpyglassTarget.QSpyglassEntranceUpdate();
    }

    public static void QSpyglassScrubStart(
        object? lSpyglassContext, double lSpyglassAbscissa, double lSpyglassWidth, Func<bool> lSpyglassCapture)
    {
        if (lSpyglassContext is not QSpyglassEntrance lSpyglassTarget) { return; }
        lSpyglassTarget._qSpyglassScrubbing = lSpyglassCapture();
        lSpyglassTarget.QSpyglassScrubSend(lSpyglassAbscissa, lSpyglassWidth, false);
    }

    public static void QSpyglassScrubMove(
        object? lSpyglassContext, double lSpyglassAbscissa, double lSpyglassWidth)
    {
        if (lSpyglassContext is QSpyglassEntrance { _qSpyglassScrubbing: true } lSpyglassTarget)
        {
            lSpyglassTarget.QSpyglassScrubSend(lSpyglassAbscissa, lSpyglassWidth, false);
        }
    }

    public static void QSpyglassScrubFinish(
        object? lSpyglassContext, double lSpyglassAbscissa, double lSpyglassWidth)
    {
        if (lSpyglassContext is not QSpyglassEntrance { _qSpyglassScrubbing: true } lSpyglassTarget) { return; }
        lSpyglassTarget._qSpyglassScrubbing = false;
        lSpyglassTarget.QSpyglassScrubSend(lSpyglassAbscissa, lSpyglassWidth, true);
    }

    public static void QSpyglassScrubCancel(object? lSpyglassContext)
    {
        if (lSpyglassContext is QSpyglassEntrance lSpyglassTarget) { lSpyglassTarget._qSpyglassScrubbing = false; }
    }

    public void QSpyglassEntranceUpdate() => QSpyglassEntranceDraw();

    private void QSpyglassEntranceDraw(
        bool lSpyglassBeforeFault = false, bool lSpyglassAfterFault = false,
        LTurntableBypass? lSpyglassBypassFault = null)
    {
        if (!_qSpyglassOpenFlag) { return; }
        int lSpyglassCount = int.CreateSaturating(_qSpyglassWidth);
        double lSpyglassHalf = _qSpyglassHeight / 2d;
        double lSpyglassWidth = _qSpyglassDuration.TotalSeconds * _qSpyglassScale;
        double lSpyglassLimit = _qSpyglassDuration.TotalSeconds - lSpyglassWidth;
        double lSpyglassAnchor = Math.Clamp(_qSpyglassOrigin, 0d, lSpyglassLimit);
        TimeSpan lSpyglassOrigin = TimeSpan.FromSeconds(lSpyglassAnchor);
        TimeSpan lSpyglassEnd = TimeSpan.FromSeconds(lSpyglassAnchor + lSpyglassWidth);
        double? lSpyglassPosition = _lSpyglassTurntable.LTurntableEntranceRead(
            LTurntableSlot.LTurntableSlotStage)?.LTurntableReadingPosition.TotalSeconds;
        double? lSpyglassHead = lSpyglassPosition is { } lSpyglassMoment
            && lSpyglassMoment >= lSpyglassAnchor && lSpyglassMoment <= lSpyglassAnchor + lSpyglassWidth
            && _lTimecodeEntrance.LTimecodeEntranceMeasure(
                new LTimecodeSurface(lSpyglassMoment - lSpyglassAnchor, lSpyglassWidth))
                is LTimecodePlacementRatio lSpyglassRatio
            ? lSpyglassRatio.LTimecodeRatio * lSpyglassCount : null;
        LTurntableState lSpyglassState = _lSpyglassTurntable.LTurntableEntranceState;
        bool lSpyglassAbility = lSpyglassState.LTurntableStateCapability && lSpyglassState.LTurntableStateAudio;
        bool lSpyglassBypass = !lSpyglassAbility
            || lSpyglassState.LTurntableStateBypass == LTurntableBypass.LTurntableBypassSource;
        bool lSpyglassEmptyFlag = _qSpyglassTab == Guid.Empty || _qSpyglassDuration <= TimeSpan.Zero;
        (IReadOnlyList<LSkylinePoint> lSpyglassSource, LSeismographStatus lSpyglassSourceStatus) =
            lSpyglassEmptyFlag ? ([], LSeismographStatus.LSeismographEmptyStatus)
            : lSpyglassCount > 0 && lSpyglassWidth > 0d
                ? QSpyglassWaveRead(_qSpyglassTab, LSeismographLane.LSeismographSourceLane,
                    lSpyglassOrigin, lSpyglassEnd, lSpyglassCount, 0d, lSpyglassHalf, lSpyglassHalf)
                : ([], LSeismographStatus.LSeismographAbsentStatus);
        (IReadOnlyList<LSkylinePoint> lSpyglassResult, LSeismographStatus lSpyglassResultStatus) =
            lSpyglassEmptyFlag ? ([], LSeismographStatus.LSeismographEmptyStatus)
            : lSpyglassCount > 0 && lSpyglassWidth > 0d
                ? QSpyglassWaveRead(_qSpyglassTab, LSeismographLane.LSeismographTreatedLane,
                    lSpyglassOrigin, lSpyglassEnd, lSpyglassCount, 0d, lSpyglassHalf, lSpyglassHalf)
                : ([], LSeismographStatus.LSeismographAbsentStatus);

        QSpyglassBeforeWave = QSeismographEntrance.QSeismographWaveFormat(lSpyglassSource);
        QSpyglassBeforePresence = lSpyglassSource.Count > 0;
        QSpyglassBeforeStatus = QSpyglassStatusRead(
            lSpyglassBeforeFault, lSpyglassSourceStatus, lSpyglassSource.Count > 0);
        QSpyglassAfterWave = QSeismographEntrance.QSeismographWaveFormat(lSpyglassResult);
        QSpyglassAfterPresence = lSpyglassResult.Count > 0;
        QSpyglassAfterStatus = QSpyglassStatusRead(
            lSpyglassAfterFault, lSpyglassResultStatus, lSpyglassResult.Count > 0);
        QSpyglassHeadPresence = lSpyglassHead is not null;
        QSpyglassHeadAbscissa = lSpyglassHead ?? 0d;
        QSpyglassAbility = lSpyglassAbility;
        QSpyglassBypassState = lSpyglassBypass;
        QSpyglassTreatedState = !lSpyglassBypass;
        QSpyglassBeforeTip = lSpyglassAbility && lSpyglassBypassFault != LTurntableBypass.LTurntableBypassSource
            ? QSpyglassCaption.QSpyglassOriginTip : QSpyglassCaption.QSpyglassHostTip;
        QSpyglassAfterTip = lSpyglassAbility && lSpyglassBypassFault != LTurntableBypass.LTurntableBypassFiltration
            ? QSpyglassCaption.QSpyglassResultTip : QSpyglassCaption.QSpyglassHostTip;
        QSpyglassScrollLimit = lSpyglassLimit;
        QSpyglassScrollWidth = lSpyglassWidth;
        _ = SetProperty(ref _qSpyglassOrigin, lSpyglassAnchor, nameof(QSpyglassScrollOrigin));
        QSpyglassIncreaseState = lSpyglassWidth > 0d && _qSpyglassScale > 1d / 32d;
        QSpyglassDecreaseState = _qSpyglassScale < 1d;
    }

    private void QSpyglassScaleApply(bool lSpyglassScale)
    {
        double lSpyglassWidth = _qSpyglassDuration.TotalSeconds * _qSpyglassScale;
        _qSpyglassScale = Math.Clamp(_qSpyglassScale * (lSpyglassScale ? 0.5 : 2d), 1d / 32d, 1d);
        _qSpyglassOrigin += (lSpyglassWidth - (_qSpyglassDuration.TotalSeconds * _qSpyglassScale)) / 2d;
        QSpyglassEntranceUpdate();
    }

    private void QSpyglassBypassApply(LTurntableBypass lSpyglassBypass)
    {
        if (!_qSpyglassOpenFlag) { return; }
        if (_lSpyglassTurntable.LTurntableEntranceApply(lSpyglassBypass)
            is LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis)
        {
            QSpyglassEntranceDraw();
            return;
        }

        QSpyglassEntranceDraw(lSpyglassAfterFault: true, lSpyglassBypassFault: lSpyglassBypass);
        OnPropertyChanged(nameof(QSpyglassBypassState));
        OnPropertyChanged(nameof(QSpyglassTreatedState));
    }

    private void QSpyglassScrubSend(double lSpyglassAbscissa, double lSpyglassWidth, bool lSpyglassState)
    {
        if (lSpyglassWidth <= 0d || _qSpyglassDuration <= TimeSpan.Zero) { return; }
        if (_lTimecodeEntrance.LTimecodeEntranceMeasure(new LTimecodeSurface(lSpyglassAbscissa, lSpyglassWidth))
            is not LTimecodePlacementRatio lSpyglassRatio)
        {
            return;
        }

        TimeSpan lSpyglassMoment = TimeSpan.FromSeconds(
            _qSpyglassOrigin + (lSpyglassRatio.LTimecodeRatio * _qSpyglassDuration.TotalSeconds * _qSpyglassScale));
        LTurntableVerdict lSpyglassVerdict = _lSpyglassTurntable.LTurntableEntranceSeek(
            LTurntableSlot.LTurntableSlotStage, lSpyglassMoment,
            lSpyglassState ? LTurntablePosition.LTurntablePositionPrecision
                : LTurntablePosition.LTurntablePositionDrag);
        QSpyglassEntranceDraw(lSpyglassBeforeFault: lSpyglassVerdict
            is not (LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis));
    }

    private void QSpyglassPlaybackDraw()
    {
        if (!_qSpyglassOpenFlag) { return; }
        (QSpyglassPlaying, QSpyglassPlayLabel) = _qSpyglassCompass.QCompassPlaybackRead();
    }

    private void QSpyglassTurnHandle(LTurntableAlteration lSpyglassAlteration)
    {
        if (_qSpyglassContext is { } lSpyglassContext)
        {
            lSpyglassContext.Post(_ => QSpyglassEntranceUpdate(), null);
        }
        else
        {
            QSpyglassEntranceUpdate();
        }
    }

    private void QSpyglassFrameClose()
    {
        if (!_qSpyglassOpenFlag) { return; }
        _qSpyglassOpenFlag = false;
        _qSpyglassScrubbing = false;
        _qSpyglassCompass.QCompassPlaybackAlteration -= QSpyglassPlaybackDraw;
        _lSpyglassTurntable.LTurntableEntranceAlteration -= QSpyglassTurnHandle;
        _qSpyglassContext = null;
    }

    private string QSpyglassStatusRead(
        bool lSpyglassFault, LSeismographStatus lSpyglassStatus, bool lSpyglassPresence) =>
        lSpyglassFault ? QSpyglassCaption.QSpyglassHostTip : lSpyglassStatus switch
        {
            LSeismographStatus.LSeismographEmptyStatus => QSpyglassCaption.QSpyglassEmptyTip,
            LSeismographStatus.LSeismographLoadingStatus => QSpyglassCaption.QSpyglassLoadingTip,
            LSeismographStatus.LSeismographUpdatingStatus => QSpyglassCaption.QSpyglassUpdatingTip,
            LSeismographStatus.LSeismographReadyStatus when lSpyglassPresence => string.Empty,
            _ => QSpyglassCaption.QSpyglassHostTip,
        };

    private (IReadOnlyList<LSkylinePoint>, LSeismographStatus) QSpyglassWaveRead(
        Guid lSpyglassTab, LSeismographLane lSpyglassLane, TimeSpan lSpyglassOrigin, TimeSpan lSpyglassEnd,
        int lSpyglassColumns, double lSpyglassGutter, double lSpyglassMiddle, double lSpyglassReach)
    {
        if (_lSpyglassSeismograph is null || _lSpyglassSkyline is null)
        {
            return ([], LSeismographStatus.LSeismographAbsentStatus);
        }

        LSeismographReading lSpyglassView = _lSpyglassSeismograph.LSeismographEntranceRead(
            lSpyglassTab, lSpyglassLane, lSpyglassOrigin, lSpyglassEnd, uint.CreateChecked(lSpyglassColumns));
        if (lSpyglassView.LSeismographVerdict != LSeismographVerdict.LSeismographAcceptance)
        {
            return ([], LSeismographStatus.LSeismographAbsentStatus);
        }

        IReadOnlyList<LSkylinePoint> lSpyglassPoints =
            lSpyglassView.LSeismographStatus is LSeismographStatus.LSeismographReadyStatus
                or LSeismographStatus.LSeismographUpdatingStatus
            && lSpyglassView.LSeismographLevelList.Length > 0
                ? _lSpyglassSkyline.LSkylineEntranceResolve(new LSkylineQuery(
                    lSpyglassGutter, lSpyglassMiddle, lSpyglassReach, lSpyglassView.LSeismographLevelList))
                : [];
        return (lSpyglassPoints, lSpyglassView.LSeismographStatus);
    }
}

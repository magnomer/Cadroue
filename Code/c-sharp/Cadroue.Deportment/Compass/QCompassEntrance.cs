using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QCompassEntrance : ObservableObject
{
    private const double QCompassSliderWidth = 132d;
    private static readonly TimeSpan QCompassTickInterval = TimeSpan.FromMilliseconds(200);

    private readonly LTurntableEntrance _lCompassTurntable;
    private readonly LClockEntrance _lCompassClock;
    private readonly QSeismographEntrance? _qCompassSeismograph;
    private readonly LMilestoneEntrance? _lCompassMilestone;
    private readonly Func<string, string>? _qCompassPhrase;
    private readonly Dictionary<Guid, double> _qCompassTabVolume = [];
    private Action<Action>? _qCompassRelay;
    private Action? _qCompassTimer;
    private string? _qCompassPlayKey, _qCompassVolumeKey;
    private bool _qCompassRestoreFlag, _qCompassPerTab, _qCompassDragFlag;
    private double? _qCompassVolumeLevel, _qCompassDefaultVolume;
    private LTurntableLevel? _qCompassLevel;
    private Guid _qCompassTab;
    private double _qCompassVolumeValue = 100d;
    private bool _qCompassOpenFlag, _qCompassDetachment;

    [ObservableProperty] private QCompassCaption _qCompassCaption;
    [ObservableProperty] private bool _qCompassPlaying;
    [ObservableProperty] private string _qCompassPlayLabel = string.Empty;
    [ObservableProperty] private string _qCompassPlayHint = string.Empty;
    [ObservableProperty] private string _qCompassPlayStatus = string.Empty;
    [ObservableProperty] private bool _qCompassSectionState = true;
    [ObservableProperty] private string _qCompassVolumeReadout = string.Empty;
    [ObservableProperty] private string _qCompassVolumeStatus = string.Empty;
    [ObservableProperty] private double _qCompassTrackWidth;
    [ObservableProperty] private string _qCompassSignalHint = string.Empty;
    [ObservableProperty] private string _qCompassSignalStatus = string.Empty;
    [ObservableProperty] private double _qCompassPlayDivider = 1d;
    [ObservableProperty] private double _qCompassSectionDivider = 1d;
    [ObservableProperty] private double _qCompassRangeDivider = 1d;
    [ObservableProperty] private double _qCompassAnchorDivider = 1d;
    [ObservableProperty] private double _qCompassVolumeDivider = 1d;

    private QCompassEntrance(
        LTurntableEntrance lTurntable, LClockEntrance lClock, QSeismographEntrance? qSeismograph,
        LMilestoneEntrance? lMilestone, QCompassCaption lCompassCaption, Func<string, string>? lCompassPhrase)
    {
        (_lCompassTurntable, _lCompassClock, _qCompassSeismograph, _lCompassMilestone,
            _qCompassCaption, _qCompassPhrase) =
            (lTurntable, lClock, qSeismograph, lMilestone, lCompassCaption, lCompassPhrase);
        QCompassPlayAction = new RelayCommand(QCompassEntranceToggle);
        QCompassSignalAction = new RelayCommand(QCompassSignalToggle);
        QCompassPreviousAction = new RelayCommand(
            () => _ = QCompassPositionSeek(LMilestoneDirection.LMilestonePreviousDirection));
        QCompassNearestAction = new RelayCommand(
            () => _ = QCompassPositionSeek(LMilestoneDirection.LMilestoneNearestDirection));
        QCompassNextAction = new RelayCommand(
            () => _ = QCompassPositionSeek(LMilestoneDirection.LMilestoneNextDirection));
    }

    public double QCompassVolumeValue
    {
        get => _qCompassVolumeValue;
        set
        {
            if (SetProperty(ref _qCompassVolumeValue, value))
                QCompassVolumeApply(new LTurntableLevel(value), false);
        }
    }

    public IRelayCommand QCompassPlayAction { get; }
    public IRelayCommand QCompassSignalAction { get; }
    public IRelayCommand QCompassPreviousAction { get; }
    public IRelayCommand QCompassNearestAction { get; }
    public IRelayCommand QCompassNextAction { get; }

    public event Action? QCompassPlaybackAlteration;
    public event Action<string?>? QCompassNoticeAlteration;

    public (bool, string) QCompassPlaybackRead() =>
        (QCompassPlaying, QCompassPlaying
            ? QCompassCaption.QCompassCaptionSuspension : QCompassCaption.QCompassCaptionPlayback);

    public static QCompassEntrance QCompassEntranceCreate(
        LTurntableEntrance lTurntable, LClockEntrance lClock, QSeismographEntrance? qSeismograph = null,
        QCompassCaption? lCompassCaption = null, Func<string, string>? lCompassPhrase = null,
        LMilestoneEntrance? lMilestone = null) =>
        new(lTurntable, lClock, qSeismograph, lMilestone, lCompassCaption ?? new QCompassCaption(), lCompassPhrase);

    public void QCompassEntranceOpen(Action<Action>? lCompassRelay = null)
    {
        if (_qCompassDetachment || _qCompassOpenFlag) { return; }
        _qCompassOpenFlag = true;
        _qCompassRelay = lCompassRelay;
        _lCompassTurntable.LTurntableLevelAlteration += QCompassLevelHandle;
        QCompassTimerStart();
        QCompassCaptionApply();
        QCompassVolumeApply(new LTurntableLevel(_qCompassDefaultVolume ?? QCompassVolumeValue), false);
    }

    public void QCompassEntranceClose()
    {
        if (!_qCompassOpenFlag) { return; }
        _qCompassDetachment = true;
        _qCompassOpenFlag = false;
        QCompassTimerClear();
        _lCompassTurntable.LTurntableLevelAlteration -= QCompassLevelHandle;
        QCompassNoticeShow(null);
        (_qCompassRelay, _qCompassLevel, _qCompassDragFlag) = (null, null, false);
        _qCompassTabVolume.Clear();
    }

    public void QCompassOptionApply(string lCompassVolumeMode, uint lCompassVolumeDefault)
    {
        _qCompassPerTab = string.Equals(lCompassVolumeMode, "per_tab", StringComparison.OrdinalIgnoreCase);
        _qCompassDefaultVolume = lCompassVolumeDefault;
        if (!_qCompassOpenFlag || !_qCompassPerTab || _qCompassTab == Guid.Empty) { return; }
        if (_qCompassTabVolume.TryGetValue(_qCompassTab, out double lCompassValue))
        { QCompassVolumeApply(new LTurntableLevel(lCompassValue), false); }
        else if (_qCompassVolumeLevel is double lCompassCurrent)
        { QCompassVolumeRecord(_qCompassTab, lCompassCurrent); }
    }

    public void QCompassVolumeAdjust(int lCompassNotch)
    {
        if (!_qCompassOpenFlag) { return; }
        double lCompassCurrent = _qCompassVolumeLevel ?? QCompassVolumeValue;
        QCompassVolumeApply(new LTurntableLevel(Math.Clamp(lCompassCurrent + (lCompassNotch * 5d), 0d, 100d)), false);
    }

    public void QCompassDragApply(bool lCompassDrag)
    {
        if (lCompassDrag)
        {
            if (!QCompassPlaying) { return; }
            _qCompassDragFlag = true;
            QCompassEntranceToggle();
        }
        else if (_qCompassDragFlag)
        {
            _qCompassDragFlag = false;
            if (!QCompassPlaying) { QCompassEntranceToggle(); }
        }
    }

    public void QCompassPlaybackStart()
    {
        if (_qCompassOpenFlag && !QCompassPlaying) { QCompassEntranceToggle(); }
    }

    public void QCompassSectionSet(bool lCompassSection) => QCompassSectionState = lCompassSection;

    public void QCompassEntranceSelect(Guid lCompassTab)
    {
        bool lCompassSwitch = _qCompassTab != lCompassTab;
        if (lCompassSwitch && _qCompassOpenFlag)
        {
            if (_qCompassPerTab && _qCompassTab != Guid.Empty && _qCompassVolumeLevel is double lCompassCurrent)
            { QCompassVolumeRecord(_qCompassTab, lCompassCurrent); }
            QCompassPlayDraw(false);
        }

        _qCompassTab = lCompassTab;
        _qCompassSeismograph?.QSeismographEntranceSelect(lCompassTab);
        if (lCompassSwitch && _qCompassOpenFlag && _qCompassPerTab && lCompassTab != Guid.Empty)
        {
            double lCompassTarget = _qCompassTabVolume.TryGetValue(lCompassTab, out double lCompassValue)
                ? lCompassValue : _qCompassDefaultVolume ?? _qCompassVolumeLevel ?? 100d;
            QCompassVolumeApply(new LTurntableLevel(lCompassTarget), false);
        }

        QCompassSignalDraw();
    }

    public void QCompassEntranceUpdate()
    { _qCompassSeismograph?.QSeismographEntranceSelect(_qCompassTab); QCompassSignalDraw(); }

    public static void QCompassDividerUpdate(
        object? lCompassContext, IReadOnlyList<(double, bool)> lCompassGroupList)
    {
        if (lCompassContext is not QCompassEntrance lCompassTarget) { return; }
        double lCompassLineTop = double.NaN;
        int lCompassIndex = 0;
        foreach ((double lCompassTop, bool lCompassFlag) in lCompassGroupList)
        {
            double lCompassOpacity = 0d;
            if (lCompassFlag)
            {
                bool lCompassOrigin = double.IsNaN(lCompassLineTop) || lCompassTop > lCompassLineTop + 0.5d;
                if (lCompassOrigin) { lCompassLineTop = lCompassTop; }
                lCompassOpacity = lCompassOrigin ? 0d : 1d;
            }
            switch (lCompassIndex++)
            {
                case 1: lCompassTarget.QCompassPlayDivider = lCompassOpacity; break;
                case 2: lCompassTarget.QCompassSectionDivider = lCompassOpacity; break;
                case 3: lCompassTarget.QCompassRangeDivider = lCompassOpacity; break;
                case 4: lCompassTarget.QCompassAnchorDivider = lCompassOpacity; break;
                case 5: lCompassTarget.QCompassVolumeDivider = lCompassOpacity; break;
            }
        }
    }

    public void QCompassEntranceToggle()
    {
        if (!_qCompassOpenFlag) { return; }
        LTurntableMotion lCompassMotion = QCompassPlaying
            ? LTurntableMotion.LTurntableMotionSuspension : LTurntableMotion.LTurntableMotionPlayback;
        if (_lCompassTurntable.LTurntableEntrancePlay(LTurntableSlot.LTurntableSlotStage, lCompassMotion)
            == LTurntableVerdict.LTurntableAcceptance)
        {
            QCompassPlayDraw(!QCompassPlaying);
            _qCompassPlayKey = null;
        }
        else { _qCompassPlayKey = QCompassPlaying ? "Compass.Pause.Refused" : "Compass.Play.Refused"; }

        QCompassNoticeDraw();
    }

    public bool QCompassPositionSeek(LMilestoneDirection lCompassDirection)
    {
        if (!_qCompassOpenFlag || _lCompassMilestone is null || _qCompassTab == Guid.Empty) { return false; }
        TimeSpan lCompassCursor = _lCompassTurntable.LTurntableEntranceRead(LTurntableSlot.LTurntableSlotStage)
            ?.LTurntableReadingPosition ?? TimeSpan.Zero;
        LMilestoneLanding lCompassLanding =
            _lCompassMilestone.LMilestoneEntranceResolve(_qCompassTab, lCompassCursor, lCompassDirection);
        if (lCompassLanding.LMilestoneVerdict == LMilestoneVerdict.LMilestoneLandingMoment)
            _ = _lCompassTurntable.LTurntableEntranceSeek(LTurntableSlot.LTurntableSlotStage,
                lCompassLanding.LMilestoneMoment, LTurntablePosition.LTurntablePositionPrecision);
        return true;
    }

    private void QCompassPlayDraw(bool lCompassPlaying)
    {
        if (!_qCompassOpenFlag) { return; }
        bool lCompassFlag = QCompassPlaying != lCompassPlaying;
        QCompassPlaying = lCompassPlaying;
        QCompassPlayLabel = lCompassPlaying
            ? QCompassCaption.QCompassCaptionSuspension : QCompassCaption.QCompassCaptionPlayback;
        QCompassPlayHint = lCompassPlaying
            ? QCompassCaption.QCompassSuspensionHint : QCompassCaption.QCompassPlaybackHint;
        if (lCompassFlag) { QCompassPlaybackAlteration?.Invoke(); }
    }

    private void QCompassNoticeShow(string? lCompassMessage) => QCompassNoticeAlteration?.Invoke(lCompassMessage);

    private void QCompassNoticeDraw()
    {
        if (!_qCompassOpenFlag) { return; }
        string lCompassWord = _qCompassPlayKey is null ? string.Empty
            : _qCompassPhrase?.Invoke(_qCompassPlayKey) ?? _qCompassPlayKey;
        string lCompassStatus = _qCompassVolumeKey is null ? string.Empty
            : _qCompassPhrase?.Invoke(_qCompassVolumeKey) ?? _qCompassVolumeKey;
        QCompassPlayStatus = lCompassWord;
        QCompassVolumeStatus = lCompassStatus;
        QCompassNoticeShow(string.Join(" ", new[] { lCompassWord, lCompassStatus }
            .Where(lCompassMessage => lCompassMessage.Length > 0)));
    }

    private void QCompassCaptionApply()
    {
        if (_qCompassPhrase is { } lCompassPhrase) { QCompassCaption = QCompassCaptionBuild(lCompassPhrase); }
        if (!_qCompassOpenFlag) { return; }
        if (QCompassCaption.QCompassCaptionPlayback.Length > 0) { QCompassPlayDraw(QCompassPlaying); }
        QCompassNoticeDraw();
        QCompassSignalDraw();
    }

    private static QCompassCaption QCompassCaptionBuild(Func<string, string> lCompassPhrase) =>
        new(
            lCompassPhrase("Compass.Play.Label"), lCompassPhrase("Compass.Pause.Label"),
            lCompassPhrase("Compass.Play.Tooltip"), lCompassPhrase("Compass.Pause.Tooltip"),
            lCompassPhrase("Compass.Waveform.Label"), lCompassPhrase("Compass.Waveform.Tooltip"),
            lCompassPhrase("Compass.Waveform.On"), lCompassPhrase("Compass.Waveform.Off"),
            lCompassPhrase("Compass.Volume.Label"),
            lCompassPhrase("Compass.SectionAdd.Label"), lCompassPhrase("Compass.SectionAdd.Tooltip"),
            lCompassPhrase("Compass.SectionDelete.Label"), lCompassPhrase("Compass.SectionDelete.Tooltip"),
            lCompassPhrase("Compass.SectionStart.Label"), lCompassPhrase("Compass.SectionStart.Tooltip"),
            lCompassPhrase("Compass.SectionSplit.Label"), lCompassPhrase("Compass.SectionSplit.Tooltip"),
            lCompassPhrase("Compass.SectionEnd.Label"), lCompassPhrase("Compass.SectionEnd.Tooltip"),
            lCompassPhrase("Compass.KeyframePrevious.Label"), lCompassPhrase("Compass.KeyframePrevious.Tooltip"),
            lCompassPhrase("Compass.KeyframeNearest.Label"), lCompassPhrase("Compass.KeyframeNearest.Tooltip"),
            lCompassPhrase("Compass.KeyframeNext.Label"), lCompassPhrase("Compass.KeyframeNext.Tooltip"));

    private void QCompassSignalDraw(LSeismographVerdict? lCompassRefusal = null)
    {
        if (!_qCompassOpenFlag) { return; }
        LSeismographToggleState? lCompassReply = _qCompassSeismograph?.QSeismographStateRead(_qCompassTab);
        string? lCompassMessage = lCompassRefusal is null or LSeismographVerdict.LSeismographAcceptance
            ? null : _qCompassPhrase?.Invoke("Compass.Waveform.Unavailable");
        bool lCompassSignal = lCompassReply == LSeismographToggleState.LSeismographToggleActivity;
        if (lCompassReply is null or LSeismographToggleState.LSeismographToggleAbsence)
        {
            string lCompassStatus = lCompassMessage
                ?? _qCompassPhrase?.Invoke("Compass.Waveform.Unavailable") ?? string.Empty;
            QCompassSignalHint = lCompassMessage ?? lCompassStatus;
            QCompassSignalStatus = lCompassStatus;
            return;
        }

        QCompassSignalHint = lCompassMessage ?? QCompassCaption.QCompassSignalHint;
        (string lCompassWord, string lCompassKey) = lCompassSignal
            ? (QCompassCaption.QCompassSignalEnablement, "Compass.Waveform.On")
            : (QCompassCaption.QCompassSignalAbsence, "Compass.Waveform.Off");
        QCompassSignalStatus = lCompassWord.Length > 0
            ? lCompassWord : _qCompassPhrase?.Invoke(lCompassKey) ?? string.Empty;
    }

    private void QCompassVolumeApply(LTurntableLevel lCompassLevel, bool lCompassFlag)
    {
        _qCompassLevel = lCompassLevel;
        _qCompassRestoreFlag = lCompassFlag;
        LTurntableVerdict lCompassAnswer = _lCompassTurntable.LTurntableEntranceApply(
            LTurntableSlot.LTurntableSlotStage, lCompassLevel);
        if (ReferenceEquals(_qCompassLevel, lCompassLevel)) { QCompassVolumeDraw(lCompassLevel, lCompassAnswer); }
    }

    private void QCompassLevelHandle(LTurntableLevel lCompassLevel, LTurntableVerdict lCompassAnswer)
    {
        void QCompassLevelUpdate()
        {
            if (_qCompassOpenFlag && ReferenceEquals(_qCompassLevel, lCompassLevel))
                QCompassVolumeDraw(lCompassLevel, lCompassAnswer);
        }

        if (_qCompassRelay is { } lCompassRelay) { lCompassRelay(QCompassLevelUpdate); }
        else { QCompassLevelUpdate(); }
    }

    private void QCompassVolumeDraw(LTurntableLevel lCompassLevel, LTurntableVerdict lCompassAnswer)
    {
        if (!_qCompassOpenFlag) { return; }
        if (lCompassAnswer == LTurntableVerdict.LTurntableRefusal && !_qCompassRestoreFlag
            && _qCompassVolumeLevel is double lCompassValue)
        { QCompassVolumeApply(new LTurntableLevel(lCompassValue), true); return; }

        if (lCompassAnswer is LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis)
        {
            double lCompassVolume = lCompassLevel.LTurntableLevelVolume;
            if (_qCompassPerTab && _qCompassTab != Guid.Empty) { QCompassVolumeRecord(_qCompassTab, lCompassVolume); }
            (double lCompassTrack, string lCompassReadout) = LTurntableEntrance.LTurntableVolumeRead(
                lCompassVolume, QCompassSliderWidth);
            _qCompassVolumeLevel = lCompassVolume;
            _ = SetProperty(ref _qCompassVolumeValue, lCompassVolume, nameof(QCompassVolumeValue));
            QCompassTrackWidth = lCompassTrack;
            QCompassVolumeReadout = lCompassReadout;
            _qCompassVolumeKey = _qCompassRestoreFlag ? "Compass.Volume.Refused" : null;
            _qCompassRestoreFlag = false;
        }
        else
        {
            QCompassTrackWidth = 0d;
            QCompassVolumeReadout = "?";
            _qCompassVolumeKey = !_qCompassRestoreFlag
                && lCompassAnswer == LTurntableVerdict.LTurntableDeferral
                ? "Compass.Volume.Pending" : "Compass.Volume.Unknown";
        }

        QCompassNoticeDraw();
    }

    private void QCompassVolumeRecord(Guid lCompassTab, double lCompassValue)
    { _ = _qCompassTabVolume.Remove(lCompassTab); _qCompassTabVolume.Add(lCompassTab, lCompassValue); }

    private void QCompassTimerStart()
    {
        QCompassTimerClear();
        if (!_qCompassOpenFlag) { return; }
        _qCompassTimer = _lCompassClock.LClockEntranceStart(
            new LClockSpan(QCompassTickInterval), QCompassPlaybackSync);
    }

    private void QCompassTimerClear() { _qCompassTimer?.Invoke(); _qCompassTimer = null; }

    private void QCompassPlaybackSync()
    {
        _qCompassTimer = null;
        if (!_qCompassOpenFlag) { return; }
        QCompassTimerStart();
        if (!QCompassPlaying) { return; }
        LTurntableReading? lCompassReading =
            _lCompassTurntable.LTurntableEntranceRead(LTurntableSlot.LTurntableSlotStage);
        if (lCompassReading is null || lCompassReading.LTurntableReadingCompletion) { QCompassPlayDraw(false); }
    }

    private void QCompassSignalToggle() =>
        QCompassSignalDraw(_qCompassSeismograph?.QSeismographEntranceToggle(_qCompassTab));
}

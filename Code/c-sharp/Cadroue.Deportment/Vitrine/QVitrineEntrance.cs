using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QVitrineEntrance : ObservableObject
{
    private const double QVitrineOverlayNudge = 0.5;

    private readonly LPlinthEntrance _lVitrinePlinth;
    private readonly QCasementEntrance _qVitrineCasement;
    private readonly LTurntableEntrance _lVitrineTurntable;
    private readonly QLorgnetteEntrance _qVitrineLorgnette;
    private readonly SynchronizationContext _qVitrineContext;
    private readonly Func<string, string> _qVitrinePhrase;
    private Action<Action>? _qVitrineRelay;
    private LTurntableEngine? _qVitrineSeat;
    private LTurntableEngine? _qVitrineDefaultDriver;
    private bool? _qVitrineSource;
    private string _qVitrinePath = string.Empty;
    private string _qVitrineLibrary = string.Empty;
    private bool _qVitrineOpenFlag;
    private bool _qVitrineBounds;
    private bool _qVitrineVisibility = true;
    private bool _qVitrinePresence;
    private bool _qVitrineShield;
    private bool _qVitrineAudio;
    private bool _qVitrineAutoplay;
    private int _qVitrineSequence;

    [ObservableProperty] private QVitrineCaption _qVitrineCaption = new();
    [ObservableProperty] private object? _qVitrineHost;
    [ObservableProperty] private bool _qVitrineHostPresence;
    [ObservableProperty] private bool _qVitrineOverlayPresence;
    [ObservableProperty] private double _qVitrineOverlayOffset;
    [ObservableProperty] private bool _qVitrineFlyleafState = true;
    [ObservableProperty] private bool _qVitrineMediaPresence;
    [ObservableProperty] private bool _qVitrineAudioPresence;
    [ObservableProperty] private bool _qVitrineAudioAbility;
    [ObservableProperty] private string _qVitrineAudioLabel = string.Empty;
    [ObservableProperty] private string _qVitrineAudioTip = string.Empty;

    private QVitrineEntrance(
        LPlinthEntrance lVitrinePlinth, QCasementEntrance lVitrineCasement,
        LTurntableEntrance lVitrineTurntable, QLorgnetteEntrance lVitrineLorgnette,
        SynchronizationContext lVitrineContext, Func<string, string> lVitrinePhrase)
    {
        (_lVitrinePlinth, _qVitrineCasement, _lVitrineTurntable,
            _qVitrineLorgnette, _qVitrineContext, _qVitrinePhrase) =
            (lVitrinePlinth, lVitrineCasement, lVitrineTurntable,
                lVitrineLorgnette, lVitrineContext, lVitrinePhrase);
        QVitrineCloseAction = new RelayCommand(() => QVitrineEntranceDismissal?.Invoke());
        QVitrinePreviewAction = new RelayCommand(QVitrinePreviewOpen);
        QVitrineAudioAction = new RelayCommand(QVitrineAudioChange);
        QVitrineFlyleafAction = new RelayCommand(() => QVitrineDriverSelect(LTurntableEngine.LTurntableFlyleafMode));
        QVitrineSystemAction = new RelayCommand(() => QVitrineDriverSelect(LTurntableEngine.LTurntableSystemMode));
    }

    public IRelayCommand QVitrineCloseAction { get; }
    public IRelayCommand QVitrinePreviewAction { get; }
    public IRelayCommand QVitrineAudioAction { get; }
    public IRelayCommand QVitrineFlyleafAction { get; }
    public IRelayCommand QVitrineSystemAction { get; }

    public event Action? QVitrineEntranceDismissal;
    public event Action<string>? QVitrineEntranceFault;
    public event Action? QVitrineEntranceAlteration;
    public event Action? QVitrinePlaybackAlteration;

    public static QVitrineEntrance QVitrineEntranceCreate(
        LPlinthEntrance lVitrinePlinth, QCasementEntrance lVitrineCasement,
        LTurntableEntrance lVitrineTurntable, QLorgnetteEntrance lVitrineLorgnette,
        SynchronizationContext lVitrineContext, Func<string, string> lVitrinePhrase) =>
        new(lVitrinePlinth, lVitrineCasement, lVitrineTurntable, lVitrineLorgnette, lVitrineContext, lVitrinePhrase);

    public void QVitrineEntranceOpen(Action<Action>? lVitrineRelay = null)
    {
        if (_qVitrineOpenFlag) { return; }
        _qVitrineOpenFlag = true;
        _qVitrineRelay = lVitrineRelay;
        _lVitrineTurntable.LTurntableEntranceAlteration += QVitrineTurnHandle;
        _qVitrineLorgnette.QLorgnetteShieldAlteration += QVitrineShieldSet;
        QVitrineCaption = QVitrinePanel.QVitrineCaptionBuild(_qVitrinePhrase, _qVitrineLibrary);
        QVitrineStageSync();
        QVitrineEntranceUpdate();
    }

    public void QVitrineSurfaceSet(bool lVitrineVisibility)
    {
        if (_qVitrineVisibility == lVitrineVisibility) { return; }
        _qVitrineVisibility = lVitrineVisibility;
        QVitrineVisibilitySync();
    }

    public static void QVitrineOverlayApply(object? lVitrineContext, QVitrineSurface lVitrineSurface)
    {
        if (lVitrineContext is not QVitrineEntrance lVitrineTarget) { return; }
        lVitrineTarget._qVitrineBounds =
            lVitrineSurface.QVitrineSurfaceWidth > 0 && lVitrineSurface.QVitrineSurfaceHeight > 0;
        lVitrineTarget.QVitrineVisibilitySync();
        if (!lVitrineTarget.QVitrineOverlayPresence) { return; }
        lVitrineTarget._lVitrinePlinth.LPlinthEntranceSet(
            new LPlinthTarget(
                lVitrineSurface.QVitrineSurfaceOverlay, lVitrineTarget._qVitrineCasement.QCasementOwnerRead()));
        lVitrineTarget.QVitrineOverlayPlace();
    }

    public void QVitrineOverlayPlace()
    {
        if (!QVitrineOverlayPresence) { return; }
        QVitrineOverlayOffset = QVitrineOverlayNudge;
        QVitrineOverlayOffset = 0;
    }

    public void QVitrineShieldSet(bool lVitrineShield)
    {
        if (_qVitrineShield == lVitrineShield) { return; }
        _qVitrineShield = lVitrineShield;
        QVitrineVisibilitySync();
        if (QVitrineHostPresence && _qVitrineSeat == LTurntableEngine.LTurntableFlyleafMode)
        {
            _ = _lVitrineTurntable.LTurntableEntrancePrepare(LTurntableSlot.LTurntableSlotStage);
        }
    }

    public void QVitrineEntranceClose()
    {
        if (!_qVitrineOpenFlag && _qVitrineSeat is null) { return; }
        _qVitrineOpenFlag = false;
        _ = _qVitrineLorgnette.QLorgnetteEntranceRelease();
        _qVitrineLorgnette.QLorgnetteShieldAlteration -= QVitrineShieldSet;
        _lVitrineTurntable.LTurntableEntranceAlteration -= QVitrineTurnHandle;
        QVitrineHost = null;
        QVitrineHostPresence = false;
        QVitrineOverlayPresence = false;
        _ = _lVitrineTurntable.LTurntableEntranceDispose(LTurntableSlot.LTurntableSlotStage);
        (_qVitrineRelay, _qVitrineSeat, _qVitrineSource, _qVitrineBounds,
            _qVitrinePresence, _qVitrineShield, _qVitrineAudio) =
            (null, null, null, false, false, false, false);
        _qVitrinePath = string.Empty;
    }

    public void QVitrineEntranceSelect(string lVitrinePath)
    {
        _qVitrinePath = lVitrinePath;
        _qVitrineSource = lVitrinePath.Length != 0;
        if (_qVitrineSeat is not { } lVitrineDriver)
        {
            QVitrineEntranceUpdate();
            return;
        }

        if (lVitrinePath.Length == 0)
        {
            _ = QVitrineEntranceClear();
            _qVitrinePresence = false;
            QVitrineVisibilitySync();
        }
        else if (lVitrinePath != _lVitrineTurntable.LTurntableEntranceState.LTurntableStateSource)
        {
            _ = QVitrineEntranceLoad(lVitrineDriver == LTurntableEngine.LTurntableFlyleafMode
                ? new LTurntableClip(lVitrinePath, LTurntableShade.LTurntableShadePlainness)
                : new LTurntableFile(lVitrinePath, _qVitrineLibrary));
        }
        else
        {
            QVitrineEntranceUpdate();
        }
    }

    public void QVitrinePreviewApply(LSortiePreview lVitrinePreview)
    {
        LTurntableOptic lVitrineOptic = new(false, false,
            LTurntableUse.LTurntableUseActivity, lVitrinePreview.LSortieSound ?? string.Empty,
            new LTurntableTint(0, 0, 0, 0, 0), lVitrinePreview.LSortiePicture ?? string.Empty);
        if (_lVitrineTurntable.LTurntableEntranceApply(lVitrineOptic) == LTurntableVerdict.LTurntableRefusal)
        {
            QVitrineFaultShow();
        }
    }

    public void QVitrineOptionApply(string lVitrineEngine, bool lVitrineAutoplay)
    {
        _qVitrineAutoplay = lVitrineAutoplay;
        LTurntableEngine lVitrineMode = string.Equals(lVitrineEngine, "mpv", StringComparison.OrdinalIgnoreCase)
            ? LTurntableEngine.LTurntableSystemMode
            : LTurntableEngine.LTurntableFlyleafMode;
        if (_qVitrineDefaultDriver == lVitrineMode) { return; }
        _qVitrineDefaultDriver = lVitrineMode;
        if (_qVitrineOpenFlag && _qVitrineSeat is not null && _qVitrineSeat != lVitrineMode)
        {
            QVitrineDriverSelect(lVitrineMode);
        }
    }

    public void QVitrineLibrarySet(string lVitrineFolder)
    {
        _qVitrineLibrary = lVitrineFolder;
        if (_qVitrineOpenFlag)
            QVitrineCaption = QVitrinePanel.QVitrineCaptionBuild(_qVitrinePhrase, _qVitrineLibrary);
    }

    public void QVitrineAudioSet(bool lVitrineAudio)
    {
        if (_qVitrineAudio == lVitrineAudio) { return; }
        _qVitrineAudio = lVitrineAudio;
        QVitrineEntranceUpdate();
    }

    private void QVitrineStageSync()
    {
        if (!_qVitrineOpenFlag || _qVitrineSeat is not null)
        {
            return;
        }

        LTurntableEngine lVitrineMode = _qVitrineDefaultDriver == LTurntableEngine.LTurntableSystemMode
            ? LTurntableEngine.LTurntableSystemMode
            : _lVitrineTurntable.LTurntableEntranceState.LTurntableStateDriver;
        if (!QVitrineStageAttach(lVitrineMode))
        {
            QVitrineFaultShow();
            return;
        }

        QVitrineEntranceUpdate();
        _qVitrineContext.Post(_ => QVitrineEntranceSelect(_qVitrinePath), null);
    }

    private void QVitrineTurnHandle(LTurntableAlteration lVitrineAlteration)
    {
        if (_qVitrineRelay is { } lVitrineRelay)
        {
            lVitrineRelay(() => QVitrineTurnApply(lVitrineAlteration));
        }
        else
        {
            QVitrineTurnApply(lVitrineAlteration);
        }
    }

    private void QVitrineTurnApply(LTurntableAlteration lVitrineAlteration)
    {
        if (!_qVitrineOpenFlag) { return; }
        LTurntableEngine lVitrineDriver = _lVitrineTurntable.LTurntableEntranceState.LTurntableStateDriver;
        if (_qVitrineSeat is not null && _qVitrineSeat != lVitrineDriver)
        {
            _ = _qVitrineLorgnette.QLorgnetteEntranceRelease();
            if (!QVitrineStageAttach(lVitrineDriver)) { QVitrineFaultShow(); }
        }

        if (lVitrineAlteration.LTurntableAlterationSlot == LTurntableSlot.LTurntableSlotStage)
        {
            LTurntableResult lVitrineResult = lVitrineAlteration.LTurntableAlterationResult;
            LTurntableState lVitrineState = _lVitrineTurntable.LTurntableEntranceState;
            if (lVitrineAlteration.LTurntableAlterationToken is not int lVitrineToken)
            {
                if (lVitrineResult == LTurntableResult.LTurntableResultFailure) QVitrineFaultShow();
            }
            else if (lVitrineState.LTurntableStateToken == lVitrineToken
                && lVitrineState.LTurntableStateSource == _qVitrinePath)
            {
                if (lVitrineResult == LTurntableResult.LTurntableResultFailure)
                    QVitrineFaultShow(lVitrineAlteration.LTurntableAlterationMessage);
                else if (lVitrineResult == LTurntableResult.LTurntableResultSuccess && _qVitrineAutoplay)
                    QVitrinePlaybackAlteration?.Invoke();
            }
        }

        QVitrineEntranceUpdate();
    }

    private void QVitrinePreviewOpen()
    {
        if (_qVitrineLorgnette.QLorgnetteEntranceOpen(_qVitrinePath) is QLorgnetteVerdict.QLorgnetteRefusal)
        {
            QVitrineFaultShow();
        }
    }

    private LTurntableVerdict QVitrineEntranceLoad(LTurntableSource lVitrineSource) =>
        QVitrineStageRun(() =>
        {
            _qVitrinePresence = true;
            QVitrineVisibilitySync();
            if (_qVitrineSeat == LTurntableEngine.LTurntableFlyleafMode)
            {
                _ = _lVitrineTurntable.LTurntableEntrancePrepare(LTurntableSlot.LTurntableSlotStage);
            }

            return _lVitrineTurntable.LTurntableEntranceOpen(
                LTurntableSlot.LTurntableSlotStage, lVitrineSource, ++_qVitrineSequence);
        });

    private LTurntableVerdict QVitrineEntranceClear() =>
        QVitrineStageRun(() => _lVitrineTurntable.LTurntableEntranceRelease(LTurntableSlot.LTurntableSlotStage));

    private void QVitrineAudioChange()
    {
        LTurntableBypass lVitrineState = _lVitrineTurntable.LTurntableEntranceState.LTurntableStateBypass;
        LTurntableBypass lVitrineBypass = lVitrineState == LTurntableBypass.LTurntableBypassSource
            ? LTurntableBypass.LTurntableBypassFiltration : LTurntableBypass.LTurntableBypassSource;
        if (_lVitrineTurntable.LTurntableEntranceApply(lVitrineBypass)
            is LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis)
        {
            return;
        }

        _ = _lVitrineTurntable.LTurntableEntranceApply(lVitrineState);
        QVitrineFaultShow();
    }

    private void QVitrineFaultShow(string? lVitrineDetail = null) =>
        QVitrineEntranceFault?.Invoke(string.Format(_qVitrinePhrase("Dais.Fault.Playback"),
            string.IsNullOrWhiteSpace(lVitrineDetail) ? _qVitrinePhrase("Dais.Fault.Unknown") : lVitrineDetail));

    private void QVitrineDriverSelect(LTurntableEngine lVitrineDriver)
    {
        if (_qVitrineSeat == lVitrineDriver) { return; }
        LTurntableEngine? lVitrineSeat = _qVitrineSeat;
        _ = _qVitrineLorgnette.QLorgnetteEntranceRelease();
        if (!QVitrineStageAttach(lVitrineDriver) && lVitrineSeat is { } lVitrineEngine)
        {
            _ = QVitrineStageAttach(lVitrineEngine);
            QVitrineFaultShow();
        }

        QVitrineEntranceUpdate();
        QVitrineEntranceAlteration?.Invoke();
        _qVitrineContext.Post(_ => QVitrineEntranceSelect(_qVitrinePath), null);
    }

    private void QVitrineEntranceUpdate()
    {
        if (!_qVitrineOpenFlag) { return; }
        LTurntableState lVitrineState = _lVitrineTurntable.LTurntableEntranceState;
        LTurntableEngine lVitrineDriver = _qVitrineSeat ?? lVitrineState.LTurntableStateDriver;
        bool lVitrineFlyleaf = lVitrineDriver is LTurntableEngine.LTurntableFlyleafMode;
        bool lVitrinePresence = _qVitrineSource ?? lVitrineState.LTurntableStateSource.Length != 0;
        bool lVitrineHost = !lVitrineFlyleaf && lVitrineState.LTurntableStateCapability;
        bool lVitrineAbility = lVitrineHost && lVitrineState.LTurntableStateAudio;
        bool lVitrineBypass = !lVitrineAbility
            || lVitrineState.LTurntableStateBypass is LTurntableBypass.LTurntableBypassSource;

        QVitrineFlyleafState = lVitrineFlyleaf;
        QVitrineMediaPresence = lVitrinePresence;
        QVitrineAudioPresence = lVitrinePresence && _qVitrineAudio;
        QVitrineAudioAbility = lVitrineAbility;
        QVitrineAudioLabel = _qVitrinePhrase(lVitrineBypass ? "Viewer.Audio.Original" : "Viewer.Audio.Filtered");
        QVitrineAudioTip = _qVitrinePhrase(lVitrineHost ? "Viewer.Audio.SwitchTooltip" : "Viewer.Audio.MpvRequired");
    }

    private LTurntableVerdict QVitrineStageRun(Func<LTurntableVerdict> lVitrineAction)
    {
        _ = _qVitrineLorgnette.QLorgnetteEntranceRelease();
        LTurntableVerdict lVitrineVerdict = lVitrineAction();
        QVitrineEntranceUpdate();
        return lVitrineVerdict;
    }

    private bool QVitrineStageAttach(LTurntableEngine lVitrineDriver)
    {
        if (_qVitrineSeat == lVitrineDriver) { return true; }

        _qVitrineSeat = null;
        QVitrineHost = null;
        QVitrineHostPresence = false;
        QVitrineOverlayPresence = false;
        _ = _lVitrineTurntable.LTurntableEntranceDispose(LTurntableSlot.LTurntableSlotStage);
        LTurntableCradle lVitrineCradle = _lVitrineTurntable.LTurntableEntranceBuild(
            LTurntableSlot.LTurntableSlotStage, lVitrineDriver);
        if (lVitrineCradle.LTurntableCradleAnswer is not (LTurntableVerdict.LTurntableAttachment
                or LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis)
            || lVitrineCradle.LTurntableCradleHost is null)
        {
            return false;
        }

        _qVitrineSeat = lVitrineDriver;
        _qVitrinePresence = _qVitrinePath.Length > 0;
        QVitrineHost = lVitrineCradle.LTurntableCradleHost;
        QVitrineVisibilitySync();
        if (lVitrineDriver == LTurntableEngine.LTurntableFlyleafMode && QVitrineHostPresence)
        {
            _ = _lVitrineTurntable.LTurntableEntrancePrepare(LTurntableSlot.LTurntableSlotStage);
        }

        return true;
    }

    private void QVitrineVisibilitySync()
    {
        bool lVitrineHost = _qVitrineOpenFlag && _qVitrineSeat is not null && _qVitrinePresence && !_qVitrineShield;
        QVitrineHostPresence = lVitrineHost;
        QVitrineOverlayPresence = lVitrineHost && _qVitrineBounds && _qVitrineVisibility;
    }
}

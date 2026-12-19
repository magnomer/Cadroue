using Cadroue.Capsule;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QLorgnetteEntrance : ObservableObject
{
    private readonly QCasementEntrance _qLorgnetteCasement;
    private readonly LCellarEntrance _lLorgnetteCellar;
    private readonly LTurntableEntrance _lLorgnetteTurntable;
    private readonly Func<string, string> _qLorgnettePhrase;
    private string _qLorgnetteLibrary = string.Empty;
    private bool _qLorgnetteOpenFlag;

    [ObservableProperty] private object? _qLorgnetteHost;
    [ObservableProperty] private string _qLorgnetteTitle = string.Empty;
    [ObservableProperty] private bool _qLorgnettePlaying;
    [ObservableProperty] private string _qLorgnettePlayTip = string.Empty;
    [ObservableProperty] private string _qLorgnetteOffLabel = string.Empty;
    [ObservableProperty] private string _qLorgnetteOwnerLabel = string.Empty;
    [ObservableProperty] private string _qLorgnetteTopLabel = string.Empty;
    [ObservableProperty]
    [NotifyPropertyChangedFor(nameof(QLorgnetteOffState), nameof(QLorgnetteOwnerState), nameof(QLorgnetteTopState))]
    private QLorgnetteFloat _qLorgnetteFloat = QLorgnetteFloat.QLorgnetteFloatOwner;

    private QLorgnetteEntrance(
        QCasementEntrance lLorgnetteCasement,
        LTurntableEntrance lLorgnetteTurntable,
        Func<string, string> lLorgnettePhrase,
        LCellarEntrance lLorgnetteCellar)
    {
        (_qLorgnetteCasement, _lLorgnetteTurntable, _qLorgnettePhrase, _lLorgnetteCellar) =
            (lLorgnetteCasement, lLorgnetteTurntable, lLorgnettePhrase, lLorgnetteCellar);
        QLorgnettePlayAction = new RelayCommand(QLorgnettePlaybackToggle);
        QLorgnetteOffAction = new RelayCommand(() => QLorgnetteFloatSelect(QLorgnetteFloat.QLorgnetteFloatConcealment));
        QLorgnetteOwnerAction = new RelayCommand(() => QLorgnetteFloatSelect(QLorgnetteFloat.QLorgnetteFloatOwner));
        QLorgnetteTopAction = new RelayCommand(() => QLorgnetteFloatSelect(QLorgnetteFloat.QLorgnetteFloatTop));
        QLorgnetteCloseAction = new RelayCommand(() => _ = QLorgnetteEntranceRelease());
    }

    public IRelayCommand QLorgnettePlayAction { get; }
    public IRelayCommand QLorgnetteOffAction { get; }
    public IRelayCommand QLorgnetteOwnerAction { get; }
    public IRelayCommand QLorgnetteTopAction { get; }
    public IRelayCommand QLorgnetteCloseAction { get; }

    public bool QLorgnetteOffState
    {
        get => QLorgnetteFloat == QLorgnetteFloat.QLorgnetteFloatConcealment;
        set { if (value) { QLorgnetteOffAction.Execute(null); } }
    }

    public bool QLorgnetteOwnerState
    {
        get => QLorgnetteFloat == QLorgnetteFloat.QLorgnetteFloatOwner;
        set { if (value) { QLorgnetteOwnerAction.Execute(null); } }
    }

    public bool QLorgnetteTopState
    {
        get => QLorgnetteFloat == QLorgnetteFloat.QLorgnetteFloatTop;
        set { if (value) { QLorgnetteTopAction.Execute(null); } }
    }

    public event Action<bool>? QLorgnetteShieldAlteration;

    public static QLorgnetteEntrance QLorgnetteEntranceCreate(
        QCasementEntrance lLorgnetteCasement,
        LTurntableEntrance lLorgnetteTurntable,
        Func<string, string> lLorgnettePhrase,
        LCellarEntrance lLorgnetteCellar) =>
        new(lLorgnetteCasement, lLorgnetteTurntable, lLorgnettePhrase, lLorgnetteCellar);

    public void QLorgnetteLibrarySet(string lLorgnetteFolder) => _qLorgnetteLibrary = lLorgnetteFolder;

    public QLorgnetteVerdict QLorgnetteEntranceOpen(string lLorgnettePath)
    {
        if (_qLorgnetteOpenFlag || _qLorgnetteCasement.QCasementEntranceCheck(QCasementKind.QCasementPreviewFrame))
        {
            return QLorgnetteVerdict.QLorgnetteStasis;
        }

        LTurntableEngine lLorgnetteDriver = _lLorgnetteTurntable.LTurntableEntranceState.LTurntableStateDriver;
        LTurntableCradle lLorgnetteCradle = _lLorgnetteTurntable.LTurntableEntranceBuild(
            LTurntableSlot.LTurntableSlotLens, lLorgnetteDriver);
        if (lLorgnetteCradle.LTurntableCradleAnswer
                is not (LTurntableVerdict.LTurntableAttachment or LTurntableVerdict.LTurntableStasis)
            || lLorgnetteCradle.LTurntableCradleHost is null)
        {
            return QLorgnetteVerdict.QLorgnetteRefusal;
        }

        QLorgnetteHost = lLorgnetteCradle.LTurntableCradleHost;
        QLorgnetteTitle = _qLorgnettePhrase("Loupe.Window.Title");
        QLorgnetteOffLabel = _qLorgnettePhrase("Loupe.Float.Off");
        QLorgnetteOwnerLabel = _qLorgnettePhrase("Loupe.Float.Owner");
        QLorgnetteTopLabel = _qLorgnettePhrase("Loupe.Float.Top");
        QLorgnetteEntranceSet(false);
        QLorgnetteFloat lLorgnetteChoice = _lLorgnetteCellar.LCellarEntranceRead<LCellarFloat>()
            .LCellarLookupEntry?.LCellarFloatOverlay switch
        {
            LCellarLoupe.LCellarHiddenOverlay => QLorgnetteFloat.QLorgnetteFloatConcealment,
            LCellarLoupe.LCellarTopOverlay => QLorgnetteFloat.QLorgnetteFloatTop,
            _ => QLorgnetteFloat.QLorgnetteFloatOwner,
        };
        QLorgnetteFloat = lLorgnetteChoice;

        _qLorgnetteOpenFlag = true;
        bool lLorgnetteCommitment = false;
        try
        {
            if (!_qLorgnetteCasement.QCasementEntranceShow(
                QCasementKind.QCasementPreviewFrame,
                this,
                new QCasementOption(
                    QCasementPlacementTarget: LCellarWindow.LCellarZoomFrame,
                    QCasementCenterState: true,
                    QCasementCloseHandler: QLorgnetteClear)))
            {
                return QLorgnetteVerdict.QLorgnetteRefusal;
            }

            _qLorgnetteCasement.QCasementFloatApply(
                QCasementKind.QCasementPreviewFrame, QLorgnetteFloatImport(lLorgnetteChoice));
            if (!_qLorgnetteOpenFlag)
            {
                return QLorgnetteVerdict.QLorgnetteRefusal;
            }

            if (lLorgnetteDriver == LTurntableEngine.LTurntableFlyleafMode)
            {
                _ = _lLorgnetteTurntable.LTurntableEntrancePrepare(LTurntableSlot.LTurntableSlotLens);
            }

            QLorgnetteShieldAlteration?.Invoke(true);
            LTurntableSource lLorgnetteSource = lLorgnetteDriver == LTurntableEngine.LTurntableFlyleafMode
                ? new LTurntableClip(lLorgnettePath, LTurntableShade.LTurntableShadePlainness)
                : new LTurntableFile(lLorgnettePath, _qLorgnetteLibrary);
            if (_lLorgnetteTurntable.LTurntableEntranceOpen(
                    LTurntableSlot.LTurntableSlotLens, lLorgnetteSource, 0) != LTurntableVerdict.LTurntableAcceptance)
            {
                return QLorgnetteVerdict.QLorgnetteRefusal;
            }

            lLorgnetteCommitment = true;
            return QLorgnetteVerdict.QLorgnetteAcceptance;
        }
        finally
        {
            if (!lLorgnetteCommitment) { _ = QLorgnetteEntranceRelease(); }
        }
    }

    public QLorgnetteVerdict QLorgnetteEntranceRelease()
    {
        if (!_qLorgnetteOpenFlag) { return QLorgnetteVerdict.QLorgnetteStasis; }
        QLorgnetteClear();
        _qLorgnetteCasement.QCasementEntranceClose(QCasementKind.QCasementPreviewFrame);
        return QLorgnetteVerdict.QLorgnetteAcceptance;
    }

    private void QLorgnettePlaybackToggle()
    {
        LTurntableMotion lLorgnetteMotion = QLorgnettePlaying
            ? LTurntableMotion.LTurntableMotionSuspension : LTurntableMotion.LTurntableMotionPlayback;
        if (_lLorgnetteTurntable.LTurntableEntrancePlay(LTurntableSlot.LTurntableSlotLens, lLorgnetteMotion)
            == LTurntableVerdict.LTurntableAcceptance)
        {
            QLorgnetteEntranceSet(!QLorgnettePlaying);
        }
    }

    private void QLorgnetteEntranceSet(bool lLorgnetteState)
    {
        QLorgnettePlaying = lLorgnetteState;
        QLorgnettePlayTip = _qLorgnettePhrase(
            lLorgnetteState ? "Loupe.Pause.Tooltip" : "Loupe.Play.Tooltip");
    }

    private void QLorgnetteFloatSelect(QLorgnetteFloat lLorgnetteChoice)
    {
        QLorgnetteFloat = lLorgnetteChoice;
        _qLorgnetteCasement.QCasementFloatApply(
            QCasementKind.QCasementPreviewFrame, QLorgnetteFloatImport(lLorgnetteChoice));
        LCellarLoupe lLorgnetteOverlay = lLorgnetteChoice switch
        {
            QLorgnetteFloat.QLorgnetteFloatConcealment => LCellarLoupe.LCellarHiddenOverlay,
            QLorgnetteFloat.QLorgnetteFloatTop => LCellarLoupe.LCellarTopOverlay,
            _ => LCellarLoupe.LCellarOwnerOverlay,
        };
        _ = _lLorgnetteCellar.LCellarEntranceSave(new LCellarFloat(lLorgnetteOverlay));
    }

    private void QLorgnetteClear()
    {
        if (!_qLorgnetteOpenFlag) { return; }
        _qLorgnetteOpenFlag = false;
        QLorgnetteHost = null;
        _ = _lLorgnetteTurntable.LTurntableEntranceRelease(LTurntableSlot.LTurntableSlotLens);
        _ = _lLorgnetteTurntable.LTurntableEntranceDispose(LTurntableSlot.LTurntableSlotLens);
        QLorgnetteShieldAlteration?.Invoke(false);
    }

    private static QCasementFloat QLorgnetteFloatImport(QLorgnetteFloat lLorgnetteChoice) => lLorgnetteChoice switch
    {
        QLorgnetteFloat.QLorgnetteFloatConcealment => QCasementFloat.QCasementFloatConcealment,
        QLorgnetteFloat.QLorgnetteFloatTop => QCasementFloat.QCasementFloatTop,
        _ => QCasementFloat.QCasementFloatOwner,
    };
}

using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QTroupeEntrance : ObservableObject
{
    private readonly LTroupeEntrance _lTroupeReception;
    private readonly LSpectrumEntrance _lTroupeSpectrum;
    private readonly LChandlerEntrance _lTroupeChandler;
    private readonly QCasementEntrance _qTroupeCasement;
    private readonly QMissiveEntrance _qTroupeMissive;
    private readonly LRoverEntrance _lTroupeRover;
    private readonly LDoormanEntrance _lTroupeDoorman;
    private readonly Func<string, string> _qTroupePhrase;
    private readonly Action? _qTroupeProbe;
    private LTroupeSnapshot _qTroupeSnapshot;
    private string _qTroupeAppliedLayout = string.Empty, _qTroupeAppliedPalette = "Cadroue";
    private string _qTroupePaletteFolder = string.Empty, _qTroupeDefaultRoot = string.Empty;
    private string _qTroupeEffectiveRoot = string.Empty, _qTroupeDayUnit = "days";
    private bool _qTroupeOpenFlag, _qTroupeCommitStatus;
    private int _qTroupeSheetIndex;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeTabState))]
    private string _qTroupeStartupMode = "last_session";
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeMediaState), nameof(QTroupeMediaDetail))]
    private string _qTroupeMediaFolder = string.Empty;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeDefaultState))]
    private string _qTroupeLocationFolder = string.Empty;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeStorageNotice))]
    private string _qTroupeStorageKey = "file_location";
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeDaysValue))] private double _qTroupeCleanupDays = 30;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeVolumeValue))]
    private double _qTroupeVolumeDefault = 100;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupePixelsValue))] private double _qTroupeFramePixels = 10;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeDelayValue))] private double _qTroupeFrameDelay = 500;
    [ObservableProperty, NotifyPropertyChangedFor(nameof(QTroupeRetryValue))] private double _qTroupeRetryMaximum = 3;

    [ObservableProperty] private QTroupeCaption _qTroupeCaption = new();
    [ObservableProperty] private QTroupePlate _qTroupePlate = new();
    [ObservableProperty] private QTroupeNotice _qTroupeNotice = new();
    [ObservableProperty] private string _qTroupeStartupSummary = string.Empty;
    [ObservableProperty] private bool _qTroupePickerState;
    [ObservableProperty] private bool _qTroupeMediaStatus;
    [ObservableProperty] private bool _qTroupeConfirmation;
    [ObservableProperty] private bool _qTroupeRelayEmptying;
    [ObservableProperty] private string _qTroupeLayoutMode = "vertical";
    [ObservableProperty] private string _qTroupeLanguage = "en";
    [ObservableProperty] private bool _qTroupeCleanupActivity;
    [ObservableProperty] private string _qTroupeCurrentSize = "—";
    [ObservableProperty] private string _qTroupePreviewEngine = "flyleaf";
    [ObservableProperty] private bool _qTroupeAutoplay;
    [ObservableProperty] private string _qTroupeVolumeMode = "unified";
    [ObservableProperty] private string _qTroupeWheelMode = "seek";
    [ObservableProperty] private bool _qTroupeDragMode;
    [ObservableProperty] private string _qTroupeTimelineOrder = "map_first";
    [ObservableProperty] private bool _qTroupeOverlapAllowance;
    [ObservableProperty] private bool _qTroupeWaveDefault;
    [ObservableProperty] private string _qTroupeSectionPalette = "Cadroue";
    [ObservableProperty] private bool _qTroupeFailureSuspension;
    [ObservableProperty] private bool _qTroupeRetryStatus;
    [ObservableProperty] private string _qTroupeFormatLevel = "low";
    [ObservableProperty] private string _qTroupeFrameLevel = "normal";
    [ObservableProperty] private string _qTroupeWaveLevel = "low";
    [ObservableProperty] private string _qTroupeDefaultPath = string.Empty;
    [ObservableProperty] private string _qTroupeLocationDetail = string.Empty;
    [ObservableProperty] private bool _qTroupeClearState;
    [ObservableProperty] private bool _qTroupeResetState;
    [ObservableProperty] private bool _qTroupeDeleteState;
    [ObservableProperty] private string _qTroupeStatusMessage = string.Empty;
    [ObservableProperty] private bool _qTroupeStatusState;
    [ObservableProperty] private bool _qTroupeGeneralDivider;
    [ObservableProperty] private bool _qTroupeSystemDivider;
    [ObservableProperty] private bool _qTroupePlaybackDivider;
    [ObservableProperty] private bool _qTroupeTimelineDivider;

    private QTroupeEntrance(
        LTroupeEntrance lTroupeReception, LSpectrumEntrance lTroupeSpectrum, LChandlerEntrance lTroupeChandler,
        QCasementEntrance lTroupeCasement, QMissiveEntrance lTroupeMissive, LRoverEntrance lTroupeRover,
        LDoormanEntrance lTroupeDoorman, Func<string, string> lTroupePhrase, Action? lTroupeProbe)
    {
        (_lTroupeReception, _lTroupeSpectrum, _lTroupeChandler, _qTroupeCasement, _qTroupeMissive, _lTroupeRover,
            _lTroupeDoorman, _qTroupePhrase, _qTroupeProbe) = (lTroupeReception, lTroupeSpectrum, lTroupeChandler,
            lTroupeCasement, lTroupeMissive, lTroupeRover, lTroupeDoorman, lTroupePhrase, lTroupeProbe);
        (QTroupeApplyAction, QTroupeSaveAction, QTroupeCancelAction) = (
            new RelayCommand(() => QTroupeCommitRun(false)),
            new RelayCommand(() => QTroupeCommitRun(true)), new RelayCommand(QTroupeCancelRun));
        QTroupeMediaAction = new RelayCommand(() => QTroupeFolderSelect("Options.System.ChooseFFmpeg",
            "Choose FFmpeg folder", QTroupeMediaFolder, lTroupePath => QTroupeMediaFolder = lTroupePath));
        (QTroupeRevealAction, QTroupeCheckAction) = (
            new RelayCommand(() => QTroupeFolderShow(QTroupeMediaFolder.Trim(), string.Empty)),
            new RelayCommand(() => _qTroupeProbe?.Invoke()));
        QTroupeLocationAction = new RelayCommand(() => QTroupeFolderSelect("Options.System.ChooseWorkspace",
            "Choose workspace folder", QTroupeLocationFolder, lTroupePath => QTroupeLocationFolder = lTroupePath));
        QTroupeOpenAction = new RelayCommand(
            () => QTroupeFolderShow(QTroupeLocationFolder.Trim(), _qTroupeDefaultRoot));
        (QTroupeClearAction, QTroupeResetAction, QTroupeDeleteAction) = (
            new RelayCommand(() => QTroupeCleanupStart(LTroupeVerb.LTroupeVerbClearance)),
            new RelayCommand(() => QTroupeCleanupStart(LTroupeVerb.LTroupeVerbRestoration)),
            new RelayCommand(() => QTroupeCleanupStart(LTroupeVerb.LTroupeVerbDeletion)));
        (QTroupeImportAction, QTroupeExportAction, QTroupeRemoveAction) = (
            new RelayCommand(QTroupePaletteImport),
            new RelayCommand(QTroupePaletteExport), new RelayCommand<string>(QTroupePaletteRemove));
        (QTroupeFlyleafAction, QTroupeSystemAction) = (
            new RelayCommand(() => QTroupeInstallStart(LChandlerMode.LChandlerFlyleafMode)),
            new RelayCommand(() => QTroupeInstallStart(LChandlerMode.LChandlerSystemMode)));
        QTroupeFolderAction = new RelayCommand<string>(
            lTroupeKey => QTroupeFolderPrepare(QTroupeClerk.QTroupeModeRead(lTroupeKey)));
    }

    public event Action<bool>? QTroupeOrientationAlteration;
    public event Action<LTroupeSnapshot>? QTroupeSnapshotAlteration;
    public event Action<string>? QTroupePaletteAlteration;
    public event Action<string>? QTroupeLibraryAlteration;
    public QTroupeEngine QTroupeEngine { get; } = new();
    public ObservableCollection<QTroupeOption> QTroupeStartupList { get; } = [];
    public ObservableCollection<QTroupeTabItem> QTroupeTabList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeLayoutList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeLanguageList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeStorageList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeEngineList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeVolumeList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeWheelList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupeOrderList { get; } = [];
    public ObservableCollection<QTroupePaletteItem> QTroupePaletteList { get; } = [];
    public ObservableCollection<QTroupeOption> QTroupePriorityList { get; } = [];
    public IRelayCommand QTroupeApplyAction { get; }
    public IRelayCommand QTroupeSaveAction { get; }
    public IRelayCommand QTroupeCancelAction { get; }
    public IRelayCommand QTroupeMediaAction { get; }
    public IRelayCommand QTroupeRevealAction { get; }
    public IRelayCommand QTroupeCheckAction { get; }
    public IRelayCommand QTroupeLocationAction { get; }
    public IRelayCommand QTroupeOpenAction { get; }
    public IRelayCommand QTroupeClearAction { get; }
    public IRelayCommand QTroupeResetAction { get; }
    public IRelayCommand QTroupeDeleteAction { get; }
    public IRelayCommand QTroupeImportAction { get; }
    public IRelayCommand QTroupeExportAction { get; }
    public IRelayCommand<string> QTroupeRemoveAction { get; }
    public IRelayCommand QTroupeFlyleafAction { get; }
    public IRelayCommand QTroupeSystemAction { get; }
    public IRelayCommand<string> QTroupeFolderAction { get; }
    public bool QTroupeTabState =>
        string.Equals(QTroupeStartupMode, "default_tab", StringComparison.OrdinalIgnoreCase);
    public bool QTroupeMediaState => !string.IsNullOrWhiteSpace(QTroupeMediaFolder);
    public string QTroupeMediaDetail => QTroupeView.QTroupeMediaFormat(
        QTroupeMediaFolder, LCellarEntrance.LCellarMediaCheck(QTroupeMediaFolder.Trim()), _qTroupePhrase);
    public bool QTroupeDefaultState => string.IsNullOrWhiteSpace(QTroupeLocationFolder);
    public string QTroupeStorageNotice =>
        QTroupeView.QTroupeStorageFormat(QTroupeStorageKey, _qTroupeEffectiveRoot, _qTroupePhrase);
    public string QTroupeDaysValue => QTroupeView.QTroupeSliderFormat(QTroupeCleanupDays, " " + _qTroupeDayUnit);
    public string QTroupeVolumeValue => QTroupeView.QTroupeSliderFormat(QTroupeVolumeDefault, "%");
    public string QTroupePixelsValue => QTroupeView.QTroupeSliderFormat(QTroupeFramePixels, " px");
    public string QTroupeDelayValue => QTroupeView.QTroupeSliderFormat(QTroupeFrameDelay, " ms");
    public string QTroupeRetryValue => QTroupeView.QTroupeSliderFormat(QTroupeRetryMaximum, string.Empty);
    public int QTroupeSheetIndex
    {
        get => _qTroupeSheetIndex;
        set { if (SetProperty(ref _qTroupeSheetIndex, value)) QTroupeDividerUpdate(); }
    }
    public static QTroupeEntrance QTroupeEntranceCreate(
        LTroupeEntrance lTroupeReception, LSpectrumEntrance lTroupeSpectrum, LChandlerEntrance lTroupeChandler,
        QCasementEntrance lTroupeCasement, QMissiveEntrance lTroupeMissive, LRoverEntrance lTroupeRover,
        LDoormanEntrance lTroupeDoorman, Func<string, string> lTroupePhrase, Action? lTroupeProbe = null) =>
        new(lTroupeReception, lTroupeSpectrum, lTroupeChandler, lTroupeCasement, lTroupeMissive, lTroupeRover,
            lTroupeDoorman, lTroupePhrase, lTroupeProbe);
    public void QTroupeEntranceOpen()
    {
        if (_lTroupeReception.LTroupeSnapshotRead() is not { LTroupePresence: true } lTroupeReply) return;
        (_qTroupeAppliedLayout, _qTroupeAppliedPalette) =
            (lTroupeReply.LTroupeSnapshot.LTroupeLayoutMode, lTroupeReply.LTroupeSnapshot.LTroupeSectionPalette);
        QTroupeOrientationApply(_qTroupeAppliedLayout);
    }
    public void QTroupeEntranceShow()
    {
        if (_qTroupeCasement.QCasementEntranceCheck(QCasementKind.QCasementOptionFrame))
        {
            _ = _qTroupeCasement.QCasementEntranceShow(QCasementKind.QCasementOptionFrame, this, new QCasementOption());
            return;
        }
        _ = _lTroupeReception.LTroupeCourseStart();
        LTroupeSnapshotReply lTroupeDraft = _lTroupeReception.LTroupeDraftRead();
        LTroupeSnapshot lTroupeSnapshot = lTroupeDraft.LTroupePresence
            ? lTroupeDraft.LTroupeSnapshot : _lTroupeReception.LTroupeSnapshotRead().LTroupeSnapshot;
        (_qTroupeSnapshot, _qTroupeAppliedLayout, _qTroupeCommitStatus, _qTroupeOpenFlag) =
            (lTroupeSnapshot, lTroupeSnapshot.LTroupeLayoutMode, false, true);
        _qTroupeDayUnit = QTroupePhraseRead("Options.System.CleanupUnit", "days");
        QTroupeStatusSet(null); QTroupeSheetIndex = 0; QTroupeDividerUpdate();
        QTroupePanel.QTroupeOptionBuild(this, _qTroupePhrase, lTroupeSnapshot.LTroupeStartupTabs,
            () => QTroupeView.QTroupeTabSync(this, _qTroupePhrase));
        QTroupePaletteSync(); QTroupeView.QTroupeSnapshotApply(this, lTroupeSnapshot);
        QTroupeEngineSync(LChandlerMode.LChandlerFlyleafMode); QTroupeEngineSync(LChandlerMode.LChandlerSystemMode);
        QTroupeLocationSync(); QTroupeView.QTroupeTabSync(this, _qTroupePhrase);
        OnPropertyChanged(nameof(QTroupeDaysValue)); OnPropertyChanged(nameof(QTroupeMediaDetail));
        if (!_qTroupeCasement.QCasementEntranceShow(QCasementKind.QCasementOptionFrame, this,
            new QCasementOption(false, true, LCellarWindow.LCellarOptionFrame,
                QCasementCenterState: true, QCasementCloseHandler: QTroupeDialogClear))) QTroupeDialogClear();
    }
    public void QTroupeEntranceClose()
    { _qTroupeCasement.QCasementEntranceClose(QCasementKind.QCasementOptionFrame); QTroupeDialogClear(); }
    public void QTroupeEngineUpdate(LChandlerNotice lChandlerNotice)
    {
        LChandlerMode lTroupeMode = lChandlerNotice.LChandlerMode;
        if (lChandlerNotice.LChandlerNoticeKind == LChandlerNoticeKind.LChandlerNoticeRatio)
        { QTroupeClerk.QTroupeRatioApply(this, lTroupeMode, lChandlerNotice.LChandlerRatio); return; }
        if (lChandlerNotice.LChandlerNoticeKind == LChandlerNoticeKind.LChandlerNoticeCompletion)
        {
            QTroupeClerk.QTroupeEngineApply(
                this, lTroupeMode, lChandlerNotice.LChandlerInstalledFlag, false, 0, _qTroupePhrase);
            if (lTroupeMode == LChandlerMode.LChandlerSystemMode
                && lChandlerNotice.LChandlerInstalledFlag && lChandlerNotice.LChandlerLibraryPresence)
                QTroupeLibraryAlteration?.Invoke(lChandlerNotice.LChandlerLibraryFolder);
            _ = _qTroupeMissive.QMissiveEntranceShow(QTroupeClerk.QTroupeTitleFormat(lTroupeMode, _qTroupePhrase),
                QTroupeClerk.QTroupeSuccessFormat(lTroupeMode, _qTroupePhrase));
            return;
        }
        QTroupeEngineSync(lTroupeMode);
        if (lChandlerNotice.LChandlerNoticeKind == LChandlerNoticeKind.LChandlerNoticeFailure)
            _ = _qTroupeMissive.QMissiveEntranceShow(QTroupeClerk.QTroupeTitleFormat(lTroupeMode, _qTroupePhrase),
                QTroupeClerk.QTroupeFailureFormat(lTroupeMode, lChandlerNotice.LChandlerDetail, _qTroupePhrase));
    }
    private void QTroupeDividerUpdate() =>
        (QTroupeGeneralDivider, QTroupeSystemDivider, QTroupePlaybackDivider, QTroupeTimelineDivider) = (
            _qTroupeSheetIndex > 1, _qTroupeSheetIndex is 0 or > 2,
            _qTroupeSheetIndex is < 2 or 4, _qTroupeSheetIndex < 3);
    private void QTroupeCommitRun(bool lTroupeCloseFlag)
    {
        if (!_qTroupeOpenFlag) { return; }
        QTroupeStatusSet(null);
        (string lTroupeOldFolder, string lTroupeOldLanguage) =
            (_qTroupeSnapshot.LTroupeLocationFolder, _qTroupeSnapshot.LTroupeLanguage);
        LTroupeSnapshot lTroupeSnapshot = QTroupeView.QTroupeSnapshotBuild(this, _qTroupeSnapshot);
        LTroupeReply lTroupeDraftReply = _lTroupeReception.LTroupeDraftSet(lTroupeSnapshot);
        if (lTroupeDraftReply.LTroupeVerdict is not (LTroupeVerdict.LTroupeAcceptance or LTroupeVerdict.LTroupeStasis))
        { QTroupeStatusSet(QTroupeView.QTroupeFaultRead(lTroupeDraftReply.LTroupeDetail, _qTroupePhrase)); return; }
        if (QTroupeClerk.QTroupeFaultCheck(_lTroupeReception.LTroupeCourseCommit(), _qTroupePhrase) is { } lTroupeFault)
        { QTroupeStatusSet(lTroupeFault); return; }
        (_qTroupeSnapshot, _qTroupeCommitStatus, _qTroupeAppliedPalette) =
            (lTroupeSnapshot, true, lTroupeSnapshot.LTroupeSectionPalette);
        if (!string.Equals(_qTroupeAppliedLayout, lTroupeSnapshot.LTroupeLayoutMode,
            StringComparison.OrdinalIgnoreCase))
        { _qTroupeAppliedLayout = lTroupeSnapshot.LTroupeLayoutMode; QTroupeOrientationApply(_qTroupeAppliedLayout); }
        QTroupeSnapshotAlteration?.Invoke(lTroupeSnapshot);
        if (!string.Equals(lTroupeOldLanguage, lTroupeSnapshot.LTroupeLanguage, StringComparison.OrdinalIgnoreCase))
        {
            var (lTroupeTitle, lTroupeMessage) = QTroupeClerk.QTroupeRestartBuild(_qTroupePhrase);
            _ = _qTroupeMissive.QMissiveEntranceShow(lTroupeTitle, lTroupeMessage);
        }
        if (lTroupeCloseFlag) _qTroupeCasement.QCasementEntranceClose(QCasementKind.QCasementOptionFrame);
        if (!_qTroupeOpenFlag) return;
        QTroupeLocationSync();
        if (string.Equals(lTroupeOldFolder, lTroupeSnapshot.LTroupeLocationFolder, StringComparison.OrdinalIgnoreCase))
            return;
        QTroupeEngineSync(LChandlerMode.LChandlerFlyleafMode); QTroupeEngineSync(LChandlerMode.LChandlerSystemMode);
        QTroupePaletteSync();
    }
    private void QTroupeFolderSelect(
        string lTroupeKey, string lTroupeFallback, string lTroupeCurrent, Action<string> lTroupeAction)
    {
        if (QTroupePathSelect(QTroupeClerk.QTroupeFolderBuild(
            lTroupeKey, lTroupeFallback, lTroupeCurrent, _qTroupePhrase)) is { } lTroupePath)
            lTroupeAction(lTroupePath);
    }
    private string? QTroupePathSelect(LRoverSheet lTroupeSheet) => !_qTroupeOpenFlag ? null
        : _lTroupeRover.LRoverEntranceShow(_qTroupeCasement.QCasementFrameRead(QCasementKind.QCasementOptionFrame),
            lTroupeSheet) is LRoverSelection lTroupeSelection
            ? lTroupeSelection.LRoverSelectionPaths.FirstOrDefault() : null;
    private void QTroupeFolderShow(string lTroupeFolder, string lTroupeFallback)
    {
        if (!_qTroupeOpenFlag) return;
        string lTroupeTarget = string.IsNullOrWhiteSpace(lTroupeFolder) ? lTroupeFallback : lTroupeFolder;
        if (string.IsNullOrWhiteSpace(lTroupeTarget)) return;
        if (_lTroupeDoorman.LDoormanEntranceStart(lTroupeTarget) is { LDoormanReplySuccess: false } lTroupeReply)
            QTroupeStatusSet(lTroupeReply.LDoormanReplyFault);
    }
    private void QTroupeLocationSync()
    {
        (_qTroupeDefaultRoot, _qTroupeEffectiveRoot) = QTroupeView.QTroupeLocationApply(
            this, _lTroupeReception.LTroupeLocationRead(), _qTroupePhrase);
        QTroupeCurrentSize = string.IsNullOrWhiteSpace(_qTroupeEffectiveRoot)
            ? "—" : QTroupeView.QTroupeSizeFormat(LCellarEntrance.LCellarSizeRead(_qTroupeEffectiveRoot));
        OnPropertyChanged(nameof(QTroupeStorageNotice));
    }
    private void QTroupeCleanupStart(LTroupeVerb lTroupeVerb)
    {
        if (!_qTroupeOpenFlag) return;
        if (lTroupeVerb == LTroupeVerb.LTroupeVerbDeletion
            && !LCellarEntrance.LCellarFolderCheck(QTroupeClerk.QTroupeRecordRead(_qTroupeEffectiveRoot)))
        {
            _ = _qTroupeMissive.QMissiveEntranceShow(
                QTroupePhraseRead("Options.System.ClearFileRecord", "Clear file records"),
                QTroupePhraseRead("Options.System.NoFileRecord", "There is no workspace file record folder yet."));
            return;
        }
        var (lTroupeTitle, lTroupeBody, lTroupeConfirmLabel, lTroupeCancelLabel) =
            QTroupeClerk.QTroupeCleanupBuild(lTroupeVerb, _qTroupeEffectiveRoot, _qTroupePhrase);
        if (!_qTroupeMissive.QMissiveEntranceConfirm(
            lTroupeTitle, lTroupeBody, lTroupeConfirmLabel, lTroupeCancelLabel)) return;
        QTroupeStatusSet(QTroupeView.QTroupeCleanupFormat(
            _lTroupeReception.LTroupeCleanupRun(lTroupeVerb, true), _qTroupePhrase)); QTroupeLocationSync();
    }
    private void QTroupeCancelRun()
    {
        if (!_qTroupeOpenFlag) return;
        _qTroupeCommitStatus = false; _qTroupeCasement.QCasementEntranceClose(QCasementKind.QCasementOptionFrame);
    }
    private void QTroupeStatusSet(string? lTroupeMessage) =>
        (QTroupeStatusMessage, QTroupeStatusState) = string.IsNullOrWhiteSpace(lTroupeMessage)
            ? (string.Empty, false) : (lTroupeMessage, true);
    private void QTroupeDialogClear()
    {
        if (!_qTroupeOpenFlag) return; _qTroupeOpenFlag = false; QTroupeStatusSet(null);
        if (_qTroupeCommitStatus) _ = _lTroupeReception.LTroupeCourseClose();
        else _ = _lTroupeReception.LTroupeCourseCancel();
    }
    private void QTroupePaletteSync()
    {
        if (_lTroupeSpectrum.LSpectrumCollectionRead() is not { LSpectrumPresence: true } lTroupeReply) return;
        _qTroupePaletteFolder = lTroupeReply.LSpectrumCollection.LSpectrumCollectionFolder;
        QTroupePanel.QTroupePaletteBuild(
            QTroupePaletteList, lTroupeReply.LSpectrumCollection.LSpectrumEntries, _qTroupePhrase);
    }
    private void QTroupePaletteImport()
    {
        string lTroupeTitle = QTroupePhraseRead("Options.Timeline.LoadTitle", "Load Palette");
        if (QTroupePathSelect(QTroupeClerk.QTroupeSheetBuild(LRoverKind.LRoverKindFile, lTroupeTitle,
            _qTroupePaletteFolder, string.Empty, _qTroupePhrase)) is not { } lTroupePath) return;
        LSpectrumImportReply lTroupeReply = _lTroupeSpectrum.LSpectrumImportRun(lTroupePath);
        if (lTroupeReply.LSpectrumVerdict != LSpectrumVerdict.LSpectrumAcceptance)
        {
            _ = _qTroupeMissive.QMissiveEntranceShow(lTroupeTitle,
                QTroupeView.QTroupePaletteFormat(lTroupeReply.LSpectrumVerdict, _qTroupePhrase)); return;
        }
        QTroupePaletteSync();
        QTroupeSectionPalette = QTroupePanel.QTroupePaletteResolve(
            QTroupePaletteList, lTroupeReply.LSpectrumKey, "Cadroue");
    }
    private void QTroupePaletteExport()
    {
        string lTroupeKey = string.IsNullOrWhiteSpace(QTroupeSectionPalette) ? "Cadroue" : QTroupeSectionPalette;
        string lTroupeTitle = QTroupePhraseRead("Options.Timeline.SaveTitle", "Save Palette");
        if (QTroupePathSelect(QTroupeClerk.QTroupeSheetBuild(LRoverKind.LRoverKindDestination, lTroupeTitle,
            _qTroupePaletteFolder, lTroupeKey + ".json", _qTroupePhrase)) is not { } lTroupePath) return;
        if (_lTroupeSpectrum.LSpectrumExportRun(lTroupeKey, lTroupePath) is
            { LSpectrumVerdict: not LSpectrumVerdict.LSpectrumAcceptance } lTroupeReply)
            _ = _qTroupeMissive.QMissiveEntranceShow(lTroupeTitle,
                QTroupeView.QTroupeReplyFormat(lTroupeReply.LSpectrumDetail, _qTroupePhrase));
    }
    private void QTroupePaletteRemove(string? lTroupeKey)
    {
        if (!_qTroupeOpenFlag || QTroupeClerk.QTroupePaletteFind(QTroupePaletteList, lTroupeKey) is not { } lTroupeItem)
            return;
        string lTroupeTitle = QTroupePhraseRead("Options.Timeline.RemoveTitle", "Remove Palette");
        if (!_qTroupeMissive.QMissiveEntranceConfirm(lTroupeTitle,
            QTroupeView.QTroupeRemoveFormat(lTroupeItem, _qTroupePhrase),
            QTroupePhraseRead("Terms.Remove", "Remove"), QTroupePhraseRead("Terms.Cancel", "Cancel"))) return;
        LSpectrumReply lTroupeReply = _lTroupeSpectrum.LSpectrumRemoveRun(lTroupeItem.QTroupePaletteKey);
        if (lTroupeReply.LSpectrumVerdict != LSpectrumVerdict.LSpectrumAcceptance)
        {
            _ = _qTroupeMissive.QMissiveEntranceShow(lTroupeTitle,
                QTroupeView.QTroupeReplyFormat(lTroupeReply.LSpectrumDetail, _qTroupePhrase)); return;
        }
        QTroupePaletteSync();
        if (string.Equals(QTroupeSectionPalette, lTroupeItem.QTroupePaletteKey, StringComparison.OrdinalIgnoreCase))
            QTroupeSectionPalette = "Cadroue";
        if (string.Equals(_qTroupeAppliedPalette, lTroupeItem.QTroupePaletteKey, StringComparison.OrdinalIgnoreCase))
        { _qTroupeAppliedPalette = "Cadroue"; QTroupePaletteAlteration?.Invoke("Cadroue"); }
    }
    private void QTroupeEngineSync(LChandlerMode lTroupeMode) => QTroupeClerk.QTroupeEngineApply(
        this, lTroupeMode, _lTroupeChandler.LChandlerStatusRead(lTroupeMode), _qTroupePhrase);
    private void QTroupeInstallStart(LChandlerMode lTroupeMode)
    {
        if (!_qTroupeOpenFlag) return;
        LChandlerReply lTroupeReply = _lTroupeChandler.LChandlerInstallStart(lTroupeMode);
        if (lTroupeReply.LChandlerVerdict == LChandlerVerdict.LChandlerAcceptance)
        { QTroupeClerk.QTroupeRatioApply(this, lTroupeMode, 0); return; }
        _ = _qTroupeMissive.QMissiveEntranceShow(QTroupeClerk.QTroupeTitleFormat(lTroupeMode, _qTroupePhrase),
            QTroupeClerk.QTroupeFailureFormat(lTroupeMode, lTroupeReply.LChandlerDetail, _qTroupePhrase));
    }
    private void QTroupeFolderPrepare(LChandlerMode lTroupeMode)
    {
        if (!_qTroupeOpenFlag) return;
        LChandlerFolderReply lTroupeReply = _lTroupeChandler.LChandlerFolderPrepare(lTroupeMode);
        if (lTroupeReply.LChandlerVerdict == LChandlerVerdict.LChandlerAcceptance
            && !string.IsNullOrWhiteSpace(lTroupeReply.LChandlerFolder))
            QTroupeFolderShow(lTroupeReply.LChandlerFolder, string.Empty);
        else QTroupeStatusSet(QTroupeView.QTroupeReplyFormat(lTroupeReply.LChandlerDetail, _qTroupePhrase));
    }
    private string QTroupePhraseRead(string lTroupeKey, string lTroupeFallback) =>
        QTroupePanel.QTroupePhraseRead(_qTroupePhrase, lTroupeKey, lTroupeFallback);
    private void QTroupeOrientationApply(string lTroupeLayoutMode)
    {
        bool lTroupeRow = string.Equals(lTroupeLayoutMode, "horizontal", StringComparison.OrdinalIgnoreCase);
        if (lTroupeRow || string.Equals(lTroupeLayoutMode, "vertical", StringComparison.OrdinalIgnoreCase))
            QTroupeOrientationAlteration?.Invoke(lTroupeRow);
    }
}

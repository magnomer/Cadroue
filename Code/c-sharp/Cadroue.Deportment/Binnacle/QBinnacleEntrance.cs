using System.Collections.ObjectModel;
using System.IO;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QBinnacleEntrance : ObservableObject
{
    private readonly LForemanEntrance _qBinnacleForeman;
    private readonly LQuireEntrance _qBinnacleQuire;
    private readonly Func<string, string> _qBinnacleGlossary;
    private readonly QIgnitionFaultReader _qBinnacleFault;
    private readonly QMissiveEntrance _qBinnacleMissive;
    private readonly LDioramaEntrance _qBinnacleDiorama;
    private readonly LRoverEntrance _qBinnacleRover;
    private Guid? _qBinnacleStation, _qBinnacleTab;
    private Func<LDioramaLayout[]> _qBinnacleLayoutReader = null!;
    private Action<LDioramaLayout[]> _qBinnacleLayoutAction = null!;
    internal void QBinnacleLayoutAttach(Func<LDioramaLayout[]> lBinnacleLayoutReader,
        Action<LDioramaLayout[]> lBinnacleLayoutAction) =>
        (_qBinnacleLayoutReader, _qBinnacleLayoutAction) = (lBinnacleLayoutReader, lBinnacleLayoutAction);
    internal void QBinnacleLayoutUpdate()
    {
        if (_qBinnacleOpenFlag && _qBinnacleScene.Length > 0) QBinnacleSceneDraw();
    }
    private bool _qBinnacleOpenFlag, _qBinnacleGuard, _qBinnacleConfirmation = true;
    private string _qBinnacleScene = string.Empty;
    private string? _qBinnacleSceneSelection;
    [ObservableProperty] private string _qBinnacleSceneInput = string.Empty;
    [ObservableProperty] private bool _qBinnacleSceneAlteration, _qBinnacleNavigation, _qBinnacleRunning;
    [ObservableProperty] private bool _qBinnacleRestPresence, _qBinnacleStartAccess, _qBinnacleCancelAccess;
    [ObservableProperty] private bool _qBinnacleStopAccess, _qBinnacleRemoveAccess, _qBinnacleClearAccess;
    [ObservableProperty] private bool _qBinnacleEmptyAccess, _qBinnacleTabsAccess, _qBinnacleAutoAccess;
    [ObservableProperty] private bool _qBinnacleAutoState;
    [ObservableProperty] private double _qBinnacleProgress;
    [ObservableProperty] private string _qBinnacleHead = string.Empty, _qBinnacleAccent = string.Empty;
    [ObservableProperty] private string _qBinnacleTail = string.Empty, _qBinnacleStationLabel = string.Empty;
    [ObservableProperty] private string _qBinnacleNotice = string.Empty;
    [ObservableProperty] private QBinnacleCaption _qBinnacleCaption = new();

    private QBinnacleEntrance(
        LForemanEntrance lBinnacleForeman, LQuireEntrance lBinnacleQuire,
        Func<string, string> lBinnacleGlossary, QIgnitionFaultReader lBinnacleFault,
        QMissiveEntrance lBinnacleMissive, LDioramaEntrance lBinnacleDiorama, LRoverEntrance lBinnacleRover)
    {
        (_qBinnacleForeman, _qBinnacleQuire, _qBinnacleGlossary, _qBinnacleFault, _qBinnacleMissive,
            _qBinnacleDiorama, _qBinnacleRover) =
            (lBinnacleForeman, lBinnacleQuire, lBinnacleGlossary, lBinnacleFault, lBinnacleMissive,
                lBinnacleDiorama, lBinnacleRover);
        (QBinnaclePreviousAction, QBinnacleNextAction) = (
            new RelayCommand(() => QBinnacleStationMove(-1)), new RelayCommand(() => QBinnacleStationMove(1)));
        (QBinnacleStartAction, QBinnaclePauseAction, QBinnacleStopAction, QBinnacleRemoveAction) = (
            new RelayCommand(() => QBinnacleActionRun(_qBinnacleForeman.LForemanEntranceStart)),
            new RelayCommand(() => QBinnacleActionRun(_qBinnacleForeman.LForemanEntrancePause)),
            new RelayCommand(() => QBinnacleActionRun(_qBinnacleForeman.LForemanEntranceStop)),
            new RelayCommand(() => QBinnacleActionRun(_qBinnacleForeman.LForemanSelectionRemove)));
        (QBinnacleCancelAction, QBinnacleClearAction, QBinnacleEmptyAction) = (
            new RelayCommand(() => QBinnacleActionRun(
                lBinnacleStation => _qBinnacleForeman.LForemanEntranceCancel(lBinnacleStation, false, 0),
                (lBinnacleStation, lBinnacleStamp) =>
                    _qBinnacleForeman.LForemanEntranceCancel(lBinnacleStation, true, lBinnacleStamp))),
            new RelayCommand(() => QBinnacleActionRun(
                lBinnacleStation => _qBinnacleForeman.LForemanDoneClear(lBinnacleStation, false),
                (lBinnacleStation, _) => _qBinnacleForeman.LForemanDoneClear(lBinnacleStation, true))),
            new RelayCommand(() => QBinnacleActionRun(
                lBinnacleStation => _qBinnacleForeman.LForemanBoardClear(lBinnacleStation, false),
                (lBinnacleStation, _) => _qBinnacleForeman.LForemanBoardClear(lBinnacleStation, true))));
        (QBinnacleTabsAction, QBinnacleAutoAction, QBinnacleSaveAction) = (
            new RelayCommand(QBinnacleTabsClear), new RelayCommand(QBinnacleAutoToggle),
            new RelayCommand(QBinnacleSceneSave));
        (QBinnacleExportAction, QBinnacleImportAction, QBinnacleDeleteAction) = (
            new RelayCommand(QBinnacleSceneExport), new RelayCommand(QBinnacleSceneImport),
            new RelayCommand<string>(QBinnacleSceneDelete));
    }

    public ObservableCollection<string> QBinnacleSceneList { get; } = [];
    public void QBinnacleNoticeSet(string lBinnacleMessage) => QBinnacleNotice = lBinnacleMessage;
    public IRelayCommand QBinnaclePreviousAction { get; }
    public IRelayCommand QBinnacleNextAction { get; }
    public IRelayCommand QBinnacleStartAction { get; }
    public IRelayCommand QBinnaclePauseAction { get; }
    public IRelayCommand QBinnacleCancelAction { get; }
    public IRelayCommand QBinnacleStopAction { get; }
    public IRelayCommand QBinnacleRemoveAction { get; }
    public IRelayCommand QBinnacleClearAction { get; }
    public IRelayCommand QBinnacleEmptyAction { get; }
    public IRelayCommand QBinnacleTabsAction { get; }
    public IRelayCommand QBinnacleAutoAction { get; }
    public IRelayCommand QBinnacleSaveAction { get; }
    public IRelayCommand QBinnacleExportAction { get; }
    public IRelayCommand QBinnacleImportAction { get; }
    public IRelayCommand<string> QBinnacleDeleteAction { get; }

    public string? QBinnacleSceneSelection
    {
        get => _qBinnacleSceneSelection;
        set
        {
            if (!SetProperty(ref _qBinnacleSceneSelection, value) || _qBinnacleGuard) { return; }
            if (value is string lBinnacleName
                && !string.Equals(lBinnacleName, _qBinnacleScene, StringComparison.Ordinal))
            {
                if (SynchronizationContext.Current is { } lBinnacleContext)
                    lBinnacleContext.Post(_ => QBinnacleSceneLoad(lBinnacleName), null);
                else
                    QBinnacleSceneLoad(lBinnacleName);
            }
        }
    }

    public static QBinnacleEntrance QBinnacleEntranceCreate(
        LForemanEntrance lBinnacleForeman, LQuireEntrance lBinnacleQuire,
        Func<string, string> lBinnacleGlossary, QIgnitionFaultReader lBinnacleFault,
        QMissiveEntrance lBinnacleMissive, LDioramaEntrance lBinnacleDiorama, LRoverEntrance lBinnacleRover) =>
        new(lBinnacleForeman, lBinnacleQuire, lBinnacleGlossary, lBinnacleFault, lBinnacleMissive,
            lBinnacleDiorama, lBinnacleRover);

    public void QBinnacleEntranceOpen()
    {
        if (_qBinnacleOpenFlag) { return; }
        _qBinnacleOpenFlag = true;
        LDioramaReply lBinnacleCatalogue = _qBinnacleDiorama.LDioramaCatalogueLoad();
        if (lBinnacleCatalogue.LDioramaVerdict is not (LDioramaVerdict.LDioramaAcceptance
            or LDioramaVerdict.LDioramaAbsence))
            LIgnitionEntrance.LIgnitionNoticeShow(string.Format(
                _qBinnacleGlossary("Console.Fault.Scenes"), lBinnacleCatalogue.LDioramaDetail));
        QBinnacleCaptionSet();
    }
    public void QBinnacleEntranceClose() { _qBinnacleOpenFlag = false; _qBinnacleStation = null; }
    internal void QBinnacleEntranceSelect(
        LQuireTitle lBinnacleTitle, LQuireTitle[] lBinnacleTitles, bool lBinnacleForce)
    {
        Guid? lBinnacleTab = lBinnacleTitle.LQuireSelection ? lBinnacleTitle.LQuireIdentity : null;
        if (_qBinnacleTab != lBinnacleTab)
        {
            _qBinnacleTab = lBinnacleTab;
            if (lBinnacleTitle is { LQuireSelection: true, LQuireKind: LQuireKind.LQuireKindBatch })
                _qBinnacleStation = lBinnacleTab;
        }
        QBinnacleEntranceDraw(lBinnacleForce, lBinnacleTitles);
    }
    public void QBinnacleBoardUpdate() => QBinnacleEntranceDraw();
    internal void QBinnacleSelectionUpdate() =>
        QBinnacleRemoveAccess = _qBinnacleOpenFlag && _qBinnacleStation is { } lBinnacleStation
            && _qBinnacleForeman.LForemanStatusRead(lBinnacleStation) is
            { LForemanPresence: true, LForemanRemoval: true };
    internal void QBinnacleOrderUpdate(LQuireTitle[] lBinnacleTitles) => QBinnacleEntranceDraw(false, lBinnacleTitles);
    public void QBinnacleOptionApply(bool lBinnacleConfirmation) => _qBinnacleConfirmation = lBinnacleConfirmation;
    internal static string QBinnacleAnswerFormat(LForemanGateAnswer qBinnacleAnswer,
        Func<string, string> qBinnaclePhrase) =>
        QBinnacleStatus.QBinnacleAnswerFormat(qBinnacleAnswer, qBinnaclePhrase);
    private void QBinnacleCaptionSet() => QBinnacleCaption = new(
        _qBinnacleGlossary("Console.Button.Start"), _qBinnacleGlossary("Console.Button.StartTooltip"),
        _qBinnacleGlossary("Console.Button.Pause"), _qBinnacleGlossary("Console.Button.PauseTooltip"),
        _qBinnacleGlossary("Console.Button.Cancel"), _qBinnacleGlossary("Console.Button.CancelTooltip"),
        _qBinnacleGlossary("Console.Button.Stop"), _qBinnacleGlossary("Console.Button.StopTooltip"),
        _qBinnacleGlossary("Console.Button.Remove"), _qBinnacleGlossary("Console.Button.RemoveTooltip"),
        _qBinnacleGlossary("Console.Button.ClearDone"), _qBinnacleGlossary("Console.Button.ClearDoneTooltip"),
        _qBinnacleGlossary("Console.Button.ClearAll"), _qBinnacleGlossary("Console.Button.ClearAllTooltip"),
        _qBinnacleGlossary("Console.Button.ClearTabs"), _qBinnacleGlossary("Console.Button.ClearTabsTooltip"),
        _qBinnacleGlossary("Console.AutoResume.Label"), _qBinnacleGlossary("Console.AutoResume.Tooltip"),
        _qBinnacleGlossary("Console.Previous.Tooltip"), _qBinnacleGlossary("Console.Next.Tooltip"));
    private static Guid[] QBinnacleStationRead(LQuireTitle[] lBinnacleTitles) => lBinnacleTitles
        .Where(lBinnacleTitle => lBinnacleTitle.LQuireKind == LQuireKind.LQuireKindBatch)
        .Select(lBinnacleTitle => lBinnacleTitle.LQuireIdentity).ToArray();
    private void QBinnacleStationMove(int lBinnacleDirection)
    {
        LQuireTitle[] lBinnacleTitles = _qBinnacleQuire.LQuireTitlesRead();
        Guid[] lBinnacleList = QBinnacleStationRead(lBinnacleTitles);
        if (lBinnacleList.Length < 2) { return; }
        int lBinnacleIndex = Array.IndexOf(lBinnacleList, _qBinnacleStation.GetValueOrDefault()) + lBinnacleDirection;
        if (lBinnacleIndex < 0) { lBinnacleIndex = lBinnacleList.Length - 1; }
        if (lBinnacleIndex >= lBinnacleList.Length) { lBinnacleIndex = 0; }
        _qBinnacleStation = lBinnacleList.ElementAtOrDefault(lBinnacleIndex);
        QBinnacleEntranceDraw(false, lBinnacleTitles, lBinnacleList);
    }
    private void QBinnacleAutoToggle()
    {
        QBinnacleActionRun(
            lBinnacleStation => _qBinnacleForeman.LForemanAutoSet(lBinnacleStation, !QBinnacleAutoState));
        OnPropertyChanged(nameof(QBinnacleAutoState));
    }
    private void QBinnacleTabsClear()
    {
        if (_qBinnacleConfirmation && !_qBinnacleMissive.QMissiveEntranceConfirm(
            _qBinnacleGlossary("Console.Confirm.Title"), _qBinnacleGlossary("Console.ClearTabs.Confirm"),
            _qBinnacleGlossary("Terms.Clear"), _qBinnacleGlossary("Terms.Cancel"))) { return; }
        if (!_qBinnacleQuire.LQuireEntranceClear())
            QBinnacleNoticeShow(_qBinnacleGlossary("Console.Button.ClearTabs"),
                _qBinnacleGlossary("Console.Fault.Board"));
        QBinnacleEntranceDraw();
    }

    private void QBinnacleActionRun(
        Func<Guid, LForemanGateAnswer> lBinnacleAction,
        Func<Guid, ulong, LForemanGateAnswer>? lBinnacleAttempt = null)
    {
        if (_qBinnacleStation is not { } lBinnacleStation) { return; }
        LForemanGateAnswer lBinnacleAnswer = lBinnacleAction(lBinnacleStation);
        string? lBinnaclePrompt = lBinnacleAnswer.LForemanVerdict switch
        {
            LForemanVerdict.LForemanCancelPrompt => string.Format(_qBinnacleGlossary("Console.Cancel.Confirm"),
                lBinnacleAnswer is { LForemanCount: 1, LForemanDetailPresence: true }
                    ? string.Format(_qBinnacleGlossary("Console.Cancel.SingleSubject"), lBinnacleAnswer.LForemanDetail)
                    : string.Format(_qBinnacleGlossary("Console.Cancel.MultipleSubject"),
                        lBinnacleAnswer.LForemanCount)),
            LForemanVerdict.LForemanDeletePrompt => _qBinnacleGlossary("Console.ClearAll.Confirm"),
            LForemanVerdict.LForemanActivePrompt => _qBinnacleGlossary("Console.ClearAll.RunningConfirm"),
            LForemanVerdict.LForemanClearancePrompt => _qBinnacleGlossary("Console.ClearDone.Confirm"),
            _ => null,
        };
        if (lBinnaclePrompt is not null && lBinnacleAttempt is not null)
        {
            bool lBinnacleFlag = lBinnacleAnswer.LForemanVerdict == LForemanVerdict.LForemanCancelPrompt;
            if (!_qBinnacleMissive.QMissiveEntranceConfirm(
                _qBinnacleGlossary(lBinnacleFlag ? "Console.Cancel.Title" : "Console.Confirm.Title"), lBinnaclePrompt,
                _qBinnacleGlossary(lBinnacleFlag ? "Terms.Stop" : "Terms.Clear"),
                _qBinnacleGlossary(lBinnacleFlag ? "Console.Cancel.Keep" : "Terms.Cancel"))
                || _qBinnacleStation != lBinnacleStation) { return; }
            lBinnacleAnswer = lBinnacleAttempt(lBinnacleStation, lBinnacleAnswer.LForemanStamp);
        }
        if (lBinnacleAnswer.LForemanVerdict != LForemanVerdict.LForemanAcceptance)
            QBinnacleNoticeShow(
                _qBinnacleGlossary(lBinnacleAnswer.LForemanVerdict == LForemanVerdict.LForemanAdvisory
                    ? "Console.Remove.Title" : "Tab.Worklist"),
                QBinnacleStatus.QBinnacleAnswerFormat(lBinnacleAnswer, _qBinnacleGlossary));
        QBinnacleEntranceDraw();
    }

    private void QBinnacleEntranceDraw(
        bool lBinnacleForce = false, LQuireTitle[]? lBinnacleTitles = null, Guid[]? lBinnacleList = null)
    {
        if (!_qBinnacleOpenFlag) { return; }
        lBinnacleTitles ??= _qBinnacleQuire.LQuireTitlesRead();
        QBinnacleTabsAccess = lBinnacleTitles.Length > 0;
        lBinnacleList ??= QBinnacleStationRead(lBinnacleTitles);
        Guid lBinnacleStation = _qBinnacleStation is { } lBinnacleSelection
            && lBinnacleList.Contains(lBinnacleSelection)
            ? lBinnacleSelection : lBinnacleList.FirstOrDefault();
        LForemanOverview lBinnacleReply = _qBinnacleForeman.LForemanStatusRead(lBinnacleStation);
        _qBinnacleStation = lBinnacleReply.LForemanPresence ? lBinnacleReply.LForemanStation : null;
        double lBinnacleFraction = LNumeralEntrance.LNumeralFractionResolve(
            lBinnacleReply is { LForemanPresence: true }
                ? lBinnacleReply.LForemanSnapshots.Select(lBinnacleSnapshot => lBinnacleSnapshot.LForemanFraction)
                : []);
        int lBinnacleOrdinalCount = lBinnacleTitles.Count(lBinnacleTitle =>
            lBinnacleTitle.LQuireKind == LQuireKind.LQuireKindBatch && lBinnacleTitle.LQuireOrdinalPresence);
        QBinnacleReading lBinnacleReading = QBinnacleStatus.QBinnacleStatusRead(
            lBinnacleReply, lBinnacleFraction, lBinnacleOrdinalCount, _qBinnacleGlossary, _qBinnacleFault);
        (QBinnacleNavigation, QBinnacleRunning, QBinnacleRestPresence, QBinnacleStartAccess) = (
            lBinnacleReading.QBinnacleNavigation, lBinnacleReading.QBinnacleRunning,
            lBinnacleReading.QBinnacleRestPresence, lBinnacleReading.QBinnacleStartAccess);
        (QBinnacleCancelAccess, QBinnacleStopAccess, QBinnacleRemoveAccess, QBinnacleClearAccess) = (
            lBinnacleReading.QBinnacleCancelAccess, lBinnacleReading.QBinnacleStopAccess,
            lBinnacleReading.QBinnacleRemoveAccess, lBinnacleReading.QBinnacleClearAccess);
        (QBinnacleEmptyAccess, QBinnacleAutoAccess, QBinnacleAutoState, QBinnacleProgress) = (
            lBinnacleReading.QBinnacleEmptyAccess, lBinnacleReading.QBinnacleAutoAccess,
            lBinnacleReading.QBinnacleAutoState, lBinnacleReading.QBinnacleProgress);
        (QBinnacleHead, QBinnacleAccent, QBinnacleTail, QBinnacleStationLabel) = (
            lBinnacleReading.QBinnacleHead, lBinnacleReading.QBinnacleAccent,
            lBinnacleReading.QBinnacleTail, lBinnacleReading.QBinnacleStation);
        QBinnacleSceneDraw(lBinnacleForce);
    }

    private void QBinnacleSceneDraw(bool lBinnacleForce = false)
    {
        bool lBinnacleGuard = _qBinnacleGuard;
        _qBinnacleGuard = true;
        try
        {
            LDioramaView lBinnacleView = _qBinnacleDiorama.LDioramaViewRead(_qBinnacleLayoutReader());
            bool lBinnacleShift = !string.Equals(
                _qBinnacleScene, lBinnacleView.LDioramaSelection, StringComparison.Ordinal);
            _qBinnacleScene = lBinnacleView.LDioramaSelection;
            QBinnacleSceneSync(lBinnacleView.LDioramaEntries);
            QBinnacleSceneAlteration = lBinnacleView.LDioramaAlteration;
            if (lBinnacleForce || lBinnacleShift)
            {
                _qBinnacleSceneSelection = Array.IndexOf(lBinnacleView.LDioramaEntries, _qBinnacleScene) >= 0
                    ? _qBinnacleScene : null;
                OnPropertyChanged(nameof(QBinnacleSceneSelection));
                QBinnacleSceneInput = _qBinnacleScene;
                OnPropertyChanged(nameof(QBinnacleSceneInput));
            }
        }
        finally { _qBinnacleGuard = lBinnacleGuard; }
    }
    private void QBinnacleSceneSync(string[] lBinnacleEntries)
    {
        if (QBinnacleSceneList.Count == lBinnacleEntries.Length
            && QBinnacleSceneList.SequenceEqual(lBinnacleEntries)) { return; }
        QBinnacleSceneList.Clear();
        foreach (string lBinnacleEntry in lBinnacleEntries) { QBinnacleSceneList.Add(lBinnacleEntry); }
    }
    private void QBinnacleNoticeShow(string lBinnacleTitle, string lBinnacleBody)
    {
        if (_qBinnacleOpenFlag) { _ = _qBinnacleMissive.QMissiveEntranceShow(lBinnacleTitle, lBinnacleBody); }
    }
    private void QBinnacleSceneUpdate()
    {
        if (_qBinnacleOpenFlag) { QBinnacleSceneDraw(true); }
    }
    internal bool QBinnacleOccupancyRead() =>
        (QBinnacleStationRead(_qBinnacleQuire.LQuireTitlesRead()) is { Length: > 0 } lBinnacleStations
            ? lBinnacleStations : [Guid.Empty])
        .Select(_qBinnacleForeman.LForemanStatusRead)
        .Any(lBinnacleReply => lBinnacleReply is { LForemanPresence: true }
            && (lBinnacleReply.LForemanRunning || lBinnacleReply.LForemanRespite
                || lBinnacleReply.LForemanSuspension || lBinnacleReply.LForemanSnapshots.Length > 0));

    private void QBinnacleSceneLoad(string lBinnacleName)
    {
        if (!_qBinnacleOpenFlag
            || string.Equals(lBinnacleName, _qBinnacleScene, StringComparison.Ordinal)) { return; }
        if (!_qBinnacleMissive.QMissiveEntranceConfirm("Load Scene",
            $"Load scene \"{lBinnacleName}\"?", "Load", _qBinnacleGlossary("Terms.Cancel")))
        { QBinnacleSceneUpdate(); return; }
        LDioramaPrepareReply lBinnacleStage = _qBinnacleDiorama.LDioramaLoadPrepare(
            lBinnacleName, QBinnacleOccupancyRead());
        if (lBinnacleStage.LDioramaVerdict == LDioramaVerdict.LDioramaDrain
            && !_qBinnacleMissive.QMissiveEntranceConfirm("Load Scene",
                "Active work is running. Load the selected scene anyway?",
                "Load", _qBinnacleGlossary("Terms.Cancel")))
        { _qBinnacleDiorama.LDioramaTicketRelease(lBinnacleStage.LDioramaTicket); QBinnacleSceneUpdate(); return; }
        if (lBinnacleStage.LDioramaVerdict is LDioramaVerdict.LDioramaAcceptance or LDioramaVerdict.LDioramaDrain)
        {
            LDioramaRestoreReply lBinnacleOutcome = _qBinnacleDiorama.LDioramaLoadApply(lBinnacleStage.LDioramaTicket);
            if (lBinnacleOutcome.LDioramaAcceptance)
            {
                _qBinnacleLayoutAction(lBinnacleOutcome.LDioramaLayoutList);
                return;
            }
            else
                QBinnacleNoticeShow("Load Scene", lBinnacleOutcome.LDioramaReasonPresence
                    ? lBinnacleOutcome.LDioramaReason : "Could not load the selected scene.");
        }
        else
            QBinnacleNoticeShow("Load Scene", lBinnacleStage.LDioramaDetail.Length > 0
                ? lBinnacleStage.LDioramaDetail : "Could not load the selected scene.");
        QBinnacleEntranceDraw(true);
    }
    private void QBinnacleSceneDelete(string? lBinnacleName)
    {
        if (!_qBinnacleOpenFlag || string.IsNullOrEmpty(lBinnacleName)) { return; }
        LDioramaReply lBinnacleReply = _qBinnacleDiorama.LDioramaSceneDelete(lBinnacleName);
        if (lBinnacleReply.LDioramaVerdict is not (LDioramaVerdict.LDioramaAcceptance
            or LDioramaVerdict.LDioramaAbsence))
            QBinnacleNoticeShow("Delete Scene", lBinnacleReply.LDioramaDetail.Length > 0
                ? lBinnacleReply.LDioramaDetail : "Could not delete the scene.");
        QBinnacleSceneUpdate();
    }

    private void QBinnacleSceneSave()
    {
        if (!_qBinnacleOpenFlag) { return; }
        string lBinnacleName = QBinnacleSceneInput.Trim();
        var lBinnacleReply = _qBinnacleDiorama.LDioramaSceneSave(lBinnacleName, _qBinnacleLayoutReader());
        if (lBinnacleReply.LDioramaVerdict != LDioramaVerdict.LDioramaAcceptance)
            QBinnacleNoticeShow("Save Scene",
                lBinnacleReply.LDioramaVerdict == LDioramaVerdict.LDioramaNameRefusal
                    ? "Enter a scene name before saving."
                    : lBinnacleReply.LDioramaDetail.Length > 0
                        ? lBinnacleReply.LDioramaDetail : "Could not save the scene.");
        QBinnacleSceneUpdate();
    }
    private void QBinnacleSceneExport()
    {
        if (!_qBinnacleOpenFlag) { return; }
        string lBinnacleName = QBinnacleSceneInput.Trim();
        LRoverAnswer lBinnacleAnswer = _qBinnacleRover.LRoverEntranceShow(new(
            LRoverKind.LRoverKindDestination, "Export Scene", "JSON files (*.json)|*.json",
            string.Empty, lBinnacleName.Length > 0 ? lBinnacleName : "Scene", "json"));
        if (lBinnacleAnswer is not LRoverSelection { LRoverSelectionPaths: [string lBinnaclePath, ..] }) { return; }
        LDioramaReply lBinnacleReply = _qBinnacleDiorama.LDioramaFileExport(lBinnacleName, "Scene", lBinnaclePath);
        if (lBinnacleReply.LDioramaVerdict != LDioramaVerdict.LDioramaAcceptance)
            QBinnacleNoticeShow("Export Scene", lBinnacleReply.LDioramaDetail.Length > 0
                ? lBinnacleReply.LDioramaDetail : "Could not export the scene.");
    }
    private void QBinnacleSceneImport()
    {
        if (!_qBinnacleOpenFlag) { return; }
        LRoverAnswer lBinnacleAnswer = _qBinnacleRover.LRoverEntranceShow(new(
            LRoverKind.LRoverKindFile, "Import Scene", "JSON files (*.json)|*.json",
            string.Empty, string.Empty, "json"));
        if (lBinnacleAnswer is not LRoverSelection { LRoverSelectionPaths: [string lBinnaclePath, ..] }) { return; }
        string lBinnacleStem = Path.GetFileNameWithoutExtension(lBinnaclePath);
        LDioramaReply lBinnacleReply = _qBinnacleDiorama.LDioramaFileImport(
            lBinnaclePath, lBinnacleStem, "Imported Scene");
        if (lBinnacleReply.LDioramaVerdict != LDioramaVerdict.LDioramaAcceptance)
            QBinnacleNoticeShow("Import Scene", lBinnacleReply.LDioramaDetail.Length > 0
                ? lBinnacleReply.LDioramaDetail : "Could not import the scene.");
        QBinnacleSceneUpdate();
    }
}

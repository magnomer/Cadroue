using Cadroue.Capsule;
using Cadroue.Deportment.Kiln;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QFrontageEntrance : ObservableObject
{
    private const double QFrontageWidthMinimum = 900;
    private const double QFrontageWidthRail = 180;

    private readonly QCasementEntrance _qFrontageCasement;
    private readonly Func<string, string> _qFrontagePhrase;
    private readonly QIgnitionFaultReader _qFrontageFault;
    private readonly List<Action> _qFrontageCleanup = [];
    private bool _qFrontageOpenFlag;

    [ObservableProperty] private string _qFrontageTitle = "Cadroue";
    [ObservableProperty] private bool _qFrontageRow = true;
    [ObservableProperty] private double _qFrontageMinimumWidth = QFrontageWidthMinimum;

    private QFrontageEntrance(
        QCasementEntrance lFrontageCasement, QFrontagePart lFrontagePart,
        Func<string, string> lFrontagePhrase, QIgnitionFaultReader lFrontageFault)
    {
        (_qFrontageCasement, QFrontageSigil, QFrontageGantry, QFrontageDais, QFrontageBinnacle, QFrontageChord,
            _qFrontagePhrase, _qFrontageFault) =
            (lFrontageCasement, lFrontagePart.QFrontageSigil, lFrontagePart.QFrontageGantry,
            lFrontagePart.QFrontageDais, lFrontagePart.QFrontageBinnacle, lFrontagePart.QFrontageChord,
            lFrontagePhrase, lFrontageFault);
        QFrontageMinimizeAction = new RelayCommand(QFrontageMinimizeRun);
        QFrontageMaximizeAction = new RelayCommand(QFrontageMaximizeRun);
        QFrontageCloseAction = new RelayCommand(QFrontageCloseRun);
    }

    public QSigilEntrance QFrontageSigil { get; }
    public QGantryEntrance QFrontageGantry { get; }
    public QDeckingEntrance QFrontageDais { get; }
    public QBinnacleEntrance QFrontageBinnacle { get; }
    public QKeymapEntrance QFrontageChord { get; }
    public IRelayCommand QFrontageMinimizeAction { get; }
    public IRelayCommand QFrontageMaximizeAction { get; }
    public IRelayCommand QFrontageCloseAction { get; }
    public string QFrontageMinimizeLabel => _qFrontagePhrase("Program.Window.Minimize");
    public string QFrontageMaximizeLabel => _qFrontagePhrase("Program.Window.Maximize");
    public string QFrontageRestoreLabel => _qFrontagePhrase("Program.Window.Restore");
    public string QFrontageCloseLabel => _qFrontagePhrase("Terms.Close");

    public static QFrontageEntrance QFrontageEntranceCreate(
        QCasementEntrance lFrontageCasement, QFrontagePart lFrontagePart,
        Func<string, string> lFrontagePhrase, QIgnitionFaultReader lFrontageFault) =>
        new(lFrontageCasement, lFrontagePart, lFrontagePhrase, lFrontageFault);

    public static void QFrontageDropCheck(object? lFrontageContext, Action lFrontageRejectAction)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageDais.QDeckingDropCheck(lFrontageRejectAction); }
    }

    public static void QFrontageKeyCheck(
        object? lFrontageContext, string lFrontageKey, Action lFrontageHandleAction)
    {
        if (lFrontageContext is not QFrontageEntrance lFrontageTarget) { return; }
        bool lFrontageHandleFlag = false;
        QStarterEntrance.QStarterKeyHandle(
            lFrontageTarget.QFrontageDais.QDeckingStarter,
            lFrontageKey,
            () => { lFrontageHandleFlag = true; lFrontageHandleAction(); });
        if (!lFrontageHandleFlag)
        { lFrontageTarget.QFrontageDais.QDeckingMonocle.QMonocleKeyHandle(lFrontageKey, lFrontageHandleAction); }
    }

    public static void QFrontageGestureCancel(object? lFrontageContext)
    {
        if (lFrontageContext is not QFrontageEntrance lFrontageTarget) { return; }
        lFrontageTarget.QFrontageDais.QDeckingMonocle.QMonocleGestureCancel();
        lFrontageTarget.QFrontageDais.QDeckingVitrine.QVitrineOverlayPlace();
    }

    public static void QFrontageDragHandle(
        object? lFrontageContext, object? lFrontageData, string lFrontageEffects, bool lFrontageHandledFlag,
        Action lFrontageCopyAction, Action lFrontageRejectAction)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        {
            lFrontageTarget.QFrontageDais.QDeckingLading.QLadingDropCheck(
                lFrontageData as string[], lFrontageEffects, lFrontageHandledFlag,
                lFrontageCopyAction, lFrontageRejectAction);
        }
    }

    public static void QFrontageDropHandle(
        object? lFrontageContext, object? lFrontageData, string lFrontageEffects, bool lFrontageHandledFlag,
        Action lFrontageCopyAction, Action lFrontageRejectAction)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        {
            lFrontageTarget.QFrontageDais.QDeckingLading.QLadingDropApply(
                lFrontageData as string[], lFrontageEffects, lFrontageHandledFlag,
                lFrontageCopyAction, lFrontageRejectAction);
        }
    }

    public static void QFrontageKeyHandle(
        object? lFrontageContext, bool lFrontageHandledFlag, bool lFrontageRepeat, bool lFrontageActiveFlag,
        string lFrontageKey, string lFrontageSystemKey, string lFrontageModifiers,
        Action lFrontageHandleAction)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        {
            lFrontageTarget.QFrontageChord.QKeymapKeyHandle(
                lFrontageHandledFlag, lFrontageRepeat, lFrontageActiveFlag,
                lFrontageTarget.QFrontageGantry.QGantryEditState,
                lFrontageKey, lFrontageSystemKey, lFrontageModifiers, lFrontageHandleAction);
        }
    }

    public static void QFrontageInputAdd(object? lFrontageContext, object? lFrontageSender)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapFocusAdd(lFrontageSender); }
    }

    public static void QFrontageEditableAdd(
        object? lFrontageContext, object? lFrontageSender, bool lFrontageEditableFlag)
    {
        if (lFrontageEditableFlag && lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapFocusAdd(lFrontageSender); }
    }

    public static void QFrontageInputRemove(object? lFrontageContext, object? lFrontageSender)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapFocusRemove(lFrontageSender); }
    }

    public static void QFrontageDropAdd(object? lFrontageContext, object? lFrontageSender)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapDropAdd(lFrontageSender); }
    }

    public static void QFrontageDropRemove(object? lFrontageContext, object? lFrontageSender)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapDropRemove(lFrontageSender); }
    }

    public static void QFrontageInputClear(object? lFrontageContext, object? lFrontageSender)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageChord.QKeymapFocusClear(lFrontageSender); }
    }

    public static void QFrontagePressHandle(object? lFrontageContext)
    {
        if (lFrontageContext is QFrontageEntrance lFrontageTarget)
        { lFrontageTarget.QFrontageGantry.QGantryOutsideHandle(); }
    }

    internal LConductNoticeSink QFrontageNoticeCreate(
        LClockEntrance lClock, QMissiveEntrance lMissive,
        LQuireEntrance lQuire, LEpisodeEntrance lEpisode,
        QRoundsmanEntrance lRoundsman, QRosterEntrance lRoster, LSortieEntrance lSortie, QStarterEntrance lStarter,
        QLadingEntrance lLading, QCoveyEntrance lCovey, QDeckingEntrance lDeckingHost, QBinnacleEntrance lBinnacle,
        QKilnEntrance lKiln, QLadderEntrance lLadder, QClinicEntrance lClinic, QVitrineEntrance lVitrine,
        QCompassEntrance lCompass, LFootageEntrance lFootageEntrance, QWellspringEntrance lWellspring,
        QPresetEntrance lPreset, QAlmanacEntrance lAlmanac, QFlowEntrance lFlow, QVernierEntrance lVernier,
        QMonocleEntrance lMonocle, QSpyglassEntrance lSpyglass, QWatchmanEntrance lWatchman,
        QProcessingEntrance lProcessing, QTroupeEntrance lTroupe, out Action lFrontageSelection)
    {
        LQuireTitle QFrontageSelectionRead(LQuireTitle[]? lFrontageList = null) =>
            (lFrontageList ?? lQuire.LQuireTitlesRead()).FirstOrDefault(lFrontageItem => lFrontageItem.LQuireSelection);
        void QFrontageBoardUpdate() { lRoster.QRosterBoardUpdate(); lBinnacle.QBinnacleBoardUpdate(); }
        Queue<string> lFrontageNoticeList = new();
        Action? lFrontageTimer = null;
        bool lFrontageNoticeFlag = false;
        void QFrontageNoticeRun()
        {
            lFrontageTimer = null;
            while (_qFrontageOpenFlag && lFrontageNoticeList.Count != 0)
            {
                if (lLadder.QLadderGestureState
                    || _qFrontageCasement.QCasementEntranceCheck(QCasementKind.QCasementPromptFrame))
                {
                    lFrontageTimer = lClock.LClockEntranceStart(
                        new(TimeSpan.FromMilliseconds(250)), QFrontageNoticeRun);
                    return;
                }
                lFrontageNoticeFlag = true;
                _ = lMissive.QMissiveEntranceShow(
                    _qFrontagePhrase("Inspector.Detect.IssueTitle"), lFrontageNoticeList.Dequeue());
                lFrontageNoticeFlag = false;
            }
        }
        void QFrontageFailureShow(Guid lFrontageTab, string lFrontageDetail)
        {
            var lFrontageEntry = lQuire.LQuireTitlesRead().FirstOrDefault(lFrontageItem =>
                lFrontageItem.LQuireIdentity == lFrontageTab);
            string lFrontageCaption = lFrontageEntry.LQuireIdentity == Guid.Empty
                ? lFrontageTab.ToString() : QGantryEntrance.QGantryTitleRead(lFrontageEntry, _qFrontagePhrase);
            lFrontageNoticeList.Enqueue(string.Format(_qFrontagePhrase("Inspector.Detect.TabFailure"),
                lFrontageCaption, lFrontageDetail));
            if (!lFrontageNoticeFlag && lFrontageTimer is null) QFrontageNoticeRun();
        }
        lWatchman.QWatchmanFailureAlteration += QFrontageFailureShow;
        _qFrontageCleanup.Add(() =>
        {
            lWatchman.QWatchmanFailureAlteration -= QFrontageFailureShow;
            lFrontageTimer?.Invoke();
            lFrontageNoticeList.Clear();
        });
        void QFrontageDetectorApply(LWatchmanWakeEvent lFrontageEvent)
        {
            Guid lFrontageTab = lFrontageEvent.LWatchmanTab;
            LQuireTitle lFrontageTitle = QFrontageSelectionRead();
            if (lFrontageTitle.LQuireSelection && lFrontageTitle.LQuireIdentity == lFrontageTab
                && lFrontageTitle.LQuireKind == LQuireKind.LQuireKindDivision
                && lFootageEntrance.LFootageEntranceRead().LFootageOpening == lFrontageEvent.LWatchmanOpening)
            {
                lWatchman.QWatchmanSweepUpdate(lFrontageTab);
                if (lFrontageEvent.LWatchmanWakeKind == LWatchmanWakeKind.LWatchmanWakeCompletion)
                    lLadder.QLadderSectionUpdate(lFrontageEvent.LWatchmanOpening);
            }
            if (lFrontageEvent.LWatchmanWakeKind is LWatchmanWakeKind.LWatchmanWakeFailure
                or LWatchmanWakeKind.LWatchmanWakeCeiling)
            {
                string lFrontageReason = lFrontageEvent.LWatchmanWakeKind == LWatchmanWakeKind.LWatchmanWakeCeiling
                    ? _qFrontagePhrase("Inspector.Detect.SectionLimit")
                    : lFrontageEvent.LWatchmanExit is { } lFrontageExit
                        ? _qFrontageFault(
                            QIgnitionFaultMode.QIgnitionFaultSweep,
                            lFrontageExit.LWatchmanExitCode,
                            lFrontageExit.LWatchmanExitKey,
                            lFrontageExit.LWatchmanExitSymbol,
                            lFrontageExit.LWatchmanExitVisibility,
                            lFrontageEvent.LWatchmanDetail)
                        : lFrontageEvent.LWatchmanDetail;
                QFrontageFailureShow(lFrontageTab, string.Format(_qFrontagePhrase("Inspector.Detect.SourceFailure"),
                    lFrontageEvent.LWatchmanOpening, lFrontageReason));
            }
        }
        int lFrontageRevision = 0;
        void QFrontageSelectionApply(bool lFrontageTabFlag = false, bool lFrontageForce = false)
        {
            int lFrontageCurrent = ++lFrontageRevision;
            LQuireTitle[] lFrontageList = lQuire.LQuireTitlesRead();
            LQuireTitle lFrontageTitle = QFrontageSelectionRead(lFrontageList);
            if (lFrontageTabFlag)
            {
                bool lFrontageSection = lFrontageTitle is
                { LQuireSelection: true, LQuireKind: LQuireKind.LQuireKindDivision };
                lCompass.QCompassSectionSet(lFrontageSection);
                lFlow.QFlowSectionSet(lFrontageSection);
                if (!lDeckingHost.QDeckingSync(lFrontageList, lFrontageTitle))
                {
                    if (lFrontageCurrent != lFrontageRevision) return;
                    lFrontageList = lQuire.LQuireTitlesRead();
                    lFrontageTitle = QFrontageSelectionRead(lFrontageList);
                }
            }
            if (lFrontageCurrent != lFrontageRevision) return;
            lLading.QLadingEntranceShow(lFrontageTitle.LQuireIdentity);
            if (lFrontageCurrent != lFrontageRevision) return;
            lBinnacle.QBinnacleEntranceSelect(lFrontageTitle, lFrontageList, lFrontageForce);
            lPreset.QPresetSealSet(false);
            LFootageReading lFrontageFootage = lFootageEntrance.LFootageEntranceRead();
            ulong lFrontageOpening = lFrontageFootage.LFootageOpening;
            var lFrontageTrack = lPreset.QPresetEntranceAttach(lFrontageTitle.LQuireIdentity,
                lFrontageTitle.LQuireSelection ? lFrontageTitle.LQuireKind : null, lFrontageOpening);
            var lFrontagePathList = lLading.QLadingSelectionRead().QLadingSelectionPath;
            string[] lFrontagePaths = lFrontagePathList as string[] ?? lFrontagePathList.ToArray();
            var lFrontageDetector = lWatchman.QWatchmanSelectionDraw(lFrontageTitle);
            bool lFrontageAudio = lFrontageTitle.LQuireKind == LQuireKind.LQuireKindAudio;
            Guid lFrontageInspector = lFrontageTitle.LQuireSelection
                && (lFrontageAudio || lFrontageTitle.LQuireKind == LQuireKind.LQuireKindEdit)
                ? lFrontageTitle.LQuireIdentity : Guid.Empty;
            var lFrontageSheet = lMonocle.QMonocleStageApply(lFrontageInspector, null, lFrontagePaths, lFrontageAudio);
            if (lFrontageCurrent != lFrontageRevision) return;
            lProcessing.QProcessingSelectionApply(lFrontageTitle, lFrontagePaths, lFrontageSheet, lFrontageDetector);
            lSpyglass.QSpyglassEntranceSelect(lFrontageTitle.LQuireIdentity, lFrontageFootage.LFootageDuration);
            lWellspring.QWellspringEntranceSync(lFrontageFootage);
            lVitrine.QVitrinePreviewApply(lFrontageTitle.LQuireSelection
                ? lSortie.LSortiePreviewRead(lFrontageTitle.LQuireIdentity) : default);
            if (lFrontageCurrent != lFrontageRevision) return;
            var lFrontageView = lFrontageOpening == 0 ? null : lEpisode.LEpisodeEntranceRead(lFrontageOpening);
            lLadder.QLadderEntranceDraw(lFrontageOpening, lFrontageView);
            lFlow.QFlowSelectionDraw(lFrontageFootage);
            lVernier.QVernierEntranceSync(lFrontageTitle.LQuireIdentity, lFrontageOpening,
                lFrontageFootage.LFootageDuration, lFrontageView);
            lCompass.QCompassEntranceSelect(lFrontageTitle.LQuireIdentity);
            if (lFrontageCurrent != lFrontageRevision) return;
            lAlmanac.QAlmanacEntranceAttach(lFrontageView, lFrontageTrack);
            lClinic.QClinicSelectionApply(lFrontageTitle, lFrontageOpening);
            lDeckingHost.QDeckingStateSet(lFrontageTitle.LQuireKind, true);
        }
        void QFrontageNoticeApply(LConductNotice lConductNotice)
        {
            switch (lConductNotice.LConductNoticeKind)
            {
                case LConductNoticeKind.LConductNoticeAdvisory:
                    LIgnitionEntrance.LIgnitionNoticeShow(
                        System.Text.Encoding.UTF8.GetString(lConductNotice.LConductPayload)); break;
                case LConductNoticeKind.LConductNoticeStartup:
                case LConductNoticeKind.LConductNoticeTab:
                    QFrontageSelectionApply(true); break;
                case LConductNoticeKind.LConductNoticeIntake:
                    Guid lFrontageIntake = LConductEntrance.LConductIntakeRead(lConductNotice.LConductPayload);
                    lLading.QLadingEntranceUpdate(lFrontageIntake);
                    lCovey.QCoveyEntranceUpdate(lFrontageIntake);
                    break;
                case LConductNoticeKind.LMilestoneWakeNotice:
                    lVernier.QVernierEntranceUpdate(); lCompass.QCompassEntranceUpdate(); break;
                case LConductNoticeKind.LSeismographWakeNotice:
                    lSpyglass.QSpyglassEntranceUpdate(); lVernier.QVernierEntranceUpdate();
                    lCompass.QCompassEntranceUpdate(); break;
                case LConductNoticeKind.LWatchmanWakeNotice:
                    QFrontageDetectorApply(LConductEntrance.LConductDetectorRead(lConductNotice.LConductPayload));
                    break;
                case LConductNoticeKind.LFootageWakeNotice: QFrontageSelectionApply(); break;
                case LConductNoticeKind.LForemanWakeNotice:
                case LConductNoticeKind.LConductNoticeBatch: QFrontageBoardUpdate(); break;
                case LConductNoticeKind.LSalveWakeNotice:
                    lClinic.QClinicEntranceRestore();
                    lStarter.QStarterEntranceSelect(QFrontageSelectionRead().LQuireIdentity); break;
                case LConductNoticeKind.LBlueprintWakeNotice:
                    LConductEntrance.LConductStreamRead(lConductNotice.LConductPayload, lKiln.QKilnStreamUpdate); break;
                case LConductNoticeKind.LSortieWakeNotice:
                    lStarter.QStarterEntranceUpdate(); QFrontageBoardUpdate(); break;
                case LConductNoticeKind.LRoundsmanWakeNotice: lRoundsman.QRoundsmanEntranceUpdate(); break;
                case LConductNoticeKind.LChandlerWakeNotice:
                    lTroupe.QTroupeEngineUpdate(LChandlerEntrance.LChandlerNoticeRead(lConductNotice.LConductPayload));
                    break;
                case LConductNoticeKind.LRegimenWakeNotice:
                    LQuireTitle lFrontageEdit = QFrontageSelectionRead();
                    if (lFrontageEdit.LQuireSelection && lFrontageEdit.LQuireKind == LQuireKind.LQuireKindEdit)
                    {
                        var lFrontageSheet = lMonocle.QMonocleCapabilityUpdate(
                            lFrontageEdit.LQuireIdentity, lFootageEntrance.LFootageEntranceRead().LFootagePath);
                        lProcessing.QProcessingEditUpdate(lFrontageEdit.LQuireIdentity, lFrontageSheet);
                    }
                    break;
            }
        }
        lWatchman.QWatchmanCollapseAlteration += lDeckingHost.QDeckingDetectorSet;
        lProcessing.QProcessingCollapseAlteration += lDeckingHost.QDeckingStageSet;
        lDeckingHost.QDeckingLayoutAlteration += lBinnacle.QBinnacleLayoutUpdate;
        lBinnacle.QBinnacleLayoutAttach(lDeckingHost.QDeckingLayoutRead, lBinnacleLayoutList =>
        {
            lDeckingHost.QDeckingLayoutApply(lBinnacleLayoutList);
            QFrontageSelectionApply(true, true);
        });
        lFrontageSelection = () => QFrontageSelectionApply(true, true);
        return QFrontageNoticeApply;
    }

    public void QFrontageEntranceOpen()
    {
        if (_qFrontageOpenFlag) { return; }
        _qFrontageOpenFlag = true;
        string lFrontageTitle = _qFrontagePhrase("Program.Window.Title");
        if (!string.IsNullOrWhiteSpace(lFrontageTitle)) { QFrontageTitle = lFrontageTitle; }
        QFrontageGantry.QGantryEntranceOpen();
        QFrontageBinnacle.QBinnacleEntranceOpen();
        QFrontageWidthApply(QFrontageRow);
        _qFrontageCleanup.Add(_qFrontageCasement.QCasementShellAttach(this));
    }

    public void QFrontageOrientationApply(bool lFrontageRow)
    {
        QFrontageRow = lFrontageRow;
        QFrontageWidthApply(lFrontageRow);
    }

    public void QFrontageEntranceClose()
    {
        if (!_qFrontageOpenFlag) { return; }
        _qFrontageOpenFlag = false;
        QFrontageGantry.QGantryEntranceClose();
        QFrontageBinnacle.QBinnacleEntranceClose();
        foreach (Action lFrontageAction in _qFrontageCleanup) { lFrontageAction(); }
        _qFrontageCleanup.Clear();
    }

    private void QFrontageWidthApply(bool lFrontageRow)
    {
        QFrontageMinimumWidth = lFrontageRow ? QFrontageWidthMinimum : QFrontageWidthMinimum + QFrontageWidthRail;
        _qFrontageCasement.QCasementWidthApply(QFrontageMinimumWidth);
    }

    private void QFrontageMinimizeRun() => _qFrontageCasement.QCasementMinimizeRun();
    private void QFrontageMaximizeRun() => _qFrontageCasement.QCasementMaximizeToggle();
    private void QFrontageCloseRun() => _qFrontageCasement.QCasementOwnerClose();
}

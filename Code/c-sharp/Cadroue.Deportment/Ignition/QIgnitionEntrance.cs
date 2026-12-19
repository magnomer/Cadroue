using Cadroue.Capsule;
using Cadroue.Deportment.Kiln;
using Cadroue.Reception;

namespace Cadroue.Deportment;

public sealed class QIgnitionEntrance(
    QIgnitionOrder lIgnitionOrder, LIgnitionPlan lIgnitionPlan, SynchronizationContext lIgnitionContext,
    Action<QCasementEntrance> lIgnitionAttachAction, Action lIgnitionShowAction, Func<int> lIgnitionRunAction)
{
    private readonly QCasementEntrance _qIgnitionCasement = QCasementEntrance.QCasementEntranceCreate();
    public QIgnitionEntrance(
        QIgnitionOrder lIgnitionOrder, LIgnitionPlan lIgnitionPlan, SynchronizationContext lIgnitionContext,
        Action<QCasementEntrance> lIgnitionAttachAction, Action lIgnitionShowAction, Func<int> lIgnitionRunAction,
        out int lIgnitionExit) : this(lIgnitionOrder, lIgnitionPlan, lIgnitionContext,
            lIgnitionAttachAction, lIgnitionShowAction, lIgnitionRunAction) => lIgnitionExit = QIgnitionEntranceRun();
    public int QIgnitionEntranceRun()
    {
        lIgnitionAttachAction(_qIgnitionCasement);
        nint lConductLibrary = LIgnitionEntrance.LIgnitionLibraryOpen(lIgnitionPlan.LIgnitionPlanLibrary);
        bool lOvertureRetention = false;
        try { return QIgnitionStart(lConductLibrary, ref lOvertureRetention); }
        finally { if (!lOvertureRetention) LIgnitionEntrance.LIgnitionLibraryClose(lConductLibrary); }
    }
    private void QIgnitionDispatchRun(Action lIgnitionAction)
    {
        if (ReferenceEquals(SynchronizationContext.Current, lIgnitionContext)) lIgnitionAction();
        else lIgnitionContext.Post(_ => lIgnitionAction(), null);
    }
    private int QIgnitionStart(nint lConductLibrary, ref bool lOvertureRetention)
    {
        LConductEntry lConductEntry = LConductEntrance.LConductEntryRead(lConductLibrary);
        LConductSession? lConductSession = null;
        LConductNoticeSink? lOvertureSink = null;
        void LConductWakeRun(nint lConductWake)
        {
            if (lConductSession is not null)
                LConductEntrance.LConductWakeRun(lConductEntry, lConductSession, lConductWake);
        }
        lConductSession = LConductEntrance.LConductOpen(lConductEntry, lIgnitionContext,
            lConductNotice => lOvertureSink?.Invoke(lConductNotice), LConductWakeRun);
        lOvertureRetention = true;
        int lIgnitionExitCode;
        try
        {
            lIgnitionExitCode = QIgnitionStageRun(
                lConductLibrary, LConductEntrance.LConductEntranceCreate(lConductSession), out lOvertureSink);
        }
        finally
        {
            lOvertureSink = null;
            _qIgnitionCasement.QCasementEntranceClose();
            LConductCloseReply lConductReply = LConductEntrance.LConductClose(lConductEntry, lConductSession);
            if (lConductReply.LConductCloseAnswer != LConductCloseAnswer.LConductCloseOccupancy)
            {
                LConductEntrance.LConductRelease(lConductEntry, lConductSession);
                lOvertureRetention = false;
            }
            lConductSession = null;
            if (lConductReply.LConductCloseAnswer != LConductCloseAnswer.LConductCloseAcceptance)
            {
                LIgnitionEntrance.LIgnitionNoticeShow(
                    "Cadroue could not close the session. " + lConductReply.LConductDetail);
                lIgnitionExitCode = 1;
            }
        }
        return lIgnitionExitCode;
    }
    private int QIgnitionStageRun(
        nint lConductLibrary, LConductEntrance lConduct, out LConductNoticeSink lOvertureSink)
    {
        var lTroupeReception = LTroupeEntrance.LTroupeEntranceCreate(lConduct, lConductLibrary);
        LTroupeSnapshotReply lTroupeStartup = lTroupeReception.LTroupeSnapshotRead();
        string? lOvertureLanguage = lTroupeStartup.LTroupePresence
            ? lTroupeStartup.LTroupeSnapshot.LTroupeLanguage : null;
        Func<string, string> lOverturePhrase = LIgnitionEntrance.LIgnitionLanguageRead(lOvertureLanguage);
        QIgnitionFaultReader lOvertureFault = QIgnitionAnnex.QIgnitionFaultBuild(
            LIgnitionEntrance.LIgnitionFaultRead(lOvertureLanguage));
        foreach (LTroupeNotice lIgnitionNotice in lTroupeReception.LTroupeNoticeRemove())
            LIgnitionEntrance.LIgnitionNoticeShow(
                QIgnitionAnnex.QIgnitionRepairFormat(lIgnitionNotice, lOverturePhrase));
        var (lQuire, lForeman, lEpisode, lLadingEntrance) = (
            LQuireEntrance.LQuireEntranceCreate(lConduct, lConductLibrary),
            LForemanEntrance.LForemanEntranceCreate(lConduct, lConductLibrary),
            LEpisodeEntrance.LEpisodeEntranceCreate(lConduct, lConductLibrary),
            LLadingEntrance.LLadingEntranceCreate(lConduct, lConductLibrary));
        var (lSeismographEntrance, lSpectrum, lChandler) = (
            LSeismographEntrance.LSeismographEntranceCreate(lConduct, lConductLibrary),
            LSpectrumEntrance.LSpectrumEntranceCreate(lConduct, lConductLibrary),
            LChandlerEntrance.LChandlerEntranceCreate(lConduct, lConductLibrary));
        var (lGeodesy, lCellar) = (LGeodesyEntrance.LGeodesyEntranceCreate(), LCellarEntrance.LCellarEntranceCreate());
        var (lRigging, lRover) = (
            LRiggingEntrance.LRiggingEntranceCreate(),
            LRoverEntrance.LRoverEntranceCreate(_qIgnitionCasement.QCasementOwnerRead));
        _qIgnitionCasement.QCasementEntranceAttach(
            lCellar, lGeodesy, lRigging, LLacquerEntrance.LLacquerEntranceCreate());
        var (lDoorman, lNumeral, lSkyline, lClock) = (LDoormanEntrance.LDoormanEntranceCreate(),
            LNumeralEntrance.LNumeralEntranceCreate(), LSkylineEntrance.LSkylineEntranceCreate(),
            LClockEntrance.LClockEntranceCreate());
        var lMissive = QMissiveEntrance.QMissiveEntranceCreate(_qIgnitionCasement, lOverturePhrase);
        var lSigil = QSigilEntrance.QSigilEntranceCreate(lOverturePhrase);
        var lColophon = QColophonEntrance.QColophonEntranceCreate(lSigil, _qIgnitionCasement, lClock, lOverturePhrase,
            lColophonTroupe: lTroupeReception);
        lColophon.QColophonEntranceApply(new QColophonDetail(
            lIgnitionOrder.QIgnitionVersion?.ToString(3) ?? "",
            "https://github.com/magnomer/Cadroue", LIgnitionEntrance.LIgnitionPathRead("THIRD-PARTY-NOTICES.md")));
        lColophon.QColophonEntranceLink += lOvertureTarget =>
        {
            if (lDoorman.LDoormanEntranceStart(lOvertureTarget) is { LDoormanReplySuccess: false } lOvertureReply)
                LIgnitionEntrance.LIgnitionNoticeShow(QIgnitionAnnex.QIgnitionLinkFormat(
                    lOvertureTarget, lOvertureReply.LDoormanReplyFault, lOverturePhrase));
        };
        var lRoundsman = QRoundsmanEntrance.QRoundsmanEntranceCreate(
            LRoundsmanEntrance.LRoundsmanEntranceCreate(lConduct, lConductLibrary),
            _qIgnitionCasement, lOverturePhrase);
        var lTroupe = QTroupeEntrance.QTroupeEntranceCreate(lTroupeReception, lSpectrum, lChandler, _qIgnitionCasement,
            lMissive, lRover, lDoorman, lOverturePhrase, lRoundsman.QRoundsmanEntranceShow);
        var lLog = QLogEntrance.QLogEntranceCreate(LDiaryEntrance.LDiaryEntranceCreate(lConduct, lConductLibrary),
            _qIgnitionCasement, lClock, lDoorman, lMissive, lOverturePhrase, lOvertureFault);
        var lConcordance = LConcordanceEntrance.LConcordanceEntranceCreate(lConduct, lConductLibrary);
        var lKeymapEntrance = QKeymapEntrance.QKeymapEntranceCreate(
            lConcordance, _qIgnitionCasement, lMissive, lOverturePhrase);
        lSigil.QSigilEntranceSelection += lSigilChoice =>
        {
            if (lSigilChoice.QSigilSelectionItem == QSigilItem.QSigilOptionsItem) lTroupe.QTroupeEntranceShow();
            else if (lSigilChoice.QSigilSelectionItem == QSigilItem.QSigilJournalItem) lLog.QLogEntranceShow();
            else if (lSigilChoice.QSigilSelectionItem == QSigilItem.QSigilChordItem)
                lKeymapEntrance.QKeymapEntranceShow();
            else if (lSigilChoice.QSigilSelectionItem == QSigilItem.QSigilExitItem)
                _qIgnitionCasement.QCasementOwnerClose();
        };
        var lRoster = QRosterEntrance.QRosterEntranceCreate(lOverturePhrase, lOvertureFault,
            LHeadcountEntrance.LHeadcountEntranceCreate(lConduct, lConductLibrary),
            lForeman, lMissive, lQuire, lCellar, lDoorman);
        var (lSortie, lWeir) = (LSortieEntrance.LSortieEntranceCreate(lConduct, lConductLibrary),
            LWeirEntrance.LWeirEntranceCreate(lConduct, lConductLibrary));
        var lStarter = QStarterEntrance.QStarterEntranceCreate(lSortie, lWeir, lQuire, lOverturePhrase);
        var lLading = QLadingEntrance.QLadingEntranceCreate(lRover, lLadingEntrance, lOverturePhrase);
        var lCovey = QCoveyEntrance.QCoveyEntranceCreate(lOverturePhrase,
            lRigging, LCoveyEntrance.LCoveyEntranceCreate(lConduct, lConductLibrary), lLading);
        var lDiorama = LDioramaEntrance.LDioramaEntranceCreate(lConduct, lConductLibrary);
        var lBinnacle = QBinnacleEntrance.QBinnacleEntranceCreate(
            lForeman, lQuire, lOverturePhrase, lOvertureFault, lMissive, lDiorama, lRover);
        lStarter.QStarterBoardAlteration += lRoster.QRosterBoardUpdate;
        lStarter.QStarterBoardAlteration += lBinnacle.QBinnacleBoardUpdate;
        lRoster.QRosterSelectionAlteration += lBinnacle.QBinnacleSelectionUpdate;
        var lKiln = QKilnEntrance.QKilnEntranceCreate(lRover,
            LBlueprintEntrance.LBlueprintEntranceCreate(lConduct, lConductLibrary),
            _qIgnitionCasement, lOverturePhrase);
        var lLadder = QLadderEntrance.QLadderEntranceCreate(lEpisode, lNumeral, lOverturePhrase, lRigging);
        var lSeismographHost = QSeismographEntrance.QSeismographEntranceCreate(lSeismographEntrance, lSkyline);
        var lClinic = QClinicEntrance.QClinicEntranceCreate(
            LSalveEntrance.LSalveEntranceCreate(lConduct, lConductLibrary), lOverturePhrase);
        var lTurntable = LTurntableEntrance.LTurntableEntranceCreate(LTurntableEntrance.LTurntableEntranceDriver);
        var lPlinth = LPlinthEntrance.LPlinthEntranceCreate();
        try
        {
            string lIgnitionFlyleaf = QIgnitionAnnex.QIgnitionLibraryRead(
                lChandler.LChandlerStatusRead(LChandlerMode.LChandlerFlyleafMode));
            string lIgnitionLibrary = QIgnitionAnnex.QIgnitionLibraryRead(
                lChandler.LChandlerStatusRead(LChandlerMode.LChandlerSystemMode));
            _ = lTurntable.LTurntableEntranceStart(
                lIgnitionFlyleaf, LIgnitionEntrance.LIgnitionPathRead(string.Empty), string.Empty,
                LTurntableTrace.LTurntableTraceBrevity);
            void QIgnitionFaultShow(string lOvertureMessage) =>
                QIgnitionDispatchRun(() => LIgnitionEntrance.LIgnitionNoticeShow(lOvertureMessage));
            lTurntable.LTurntableEntranceNotice += lTurntableNotice =>
            {
                if (lTurntableNotice.LTurntableNoticeFault)
                    QIgnitionFaultShow(lTurntableNotice.LTurntableNoticeMessage);
            };
            var lLorgnette = QLorgnetteEntrance.QLorgnetteEntranceCreate(
                _qIgnitionCasement, lTurntable, lOverturePhrase, lCellar);
            var lVitrine = QVitrineEntrance.QVitrineEntranceCreate(
                lPlinth, _qIgnitionCasement, lTurntable, lLorgnette, lIgnitionContext, lOverturePhrase);
            lVitrine.QVitrineLibrarySet(lIgnitionLibrary);
            lLorgnette.QLorgnetteLibrarySet(lIgnitionLibrary);
            lTroupe.QTroupeLibraryAlteration += lIgnitionFolder =>
            { lVitrine.QVitrineLibrarySet(lIgnitionFolder); lLorgnette.QLorgnetteLibrarySet(lIgnitionFolder); };
            lVitrine.QVitrineEntranceFault += QIgnitionFaultShow;
            var lMilestone = LMilestoneEntrance.LMilestoneEntranceCreate(lConduct, lConductLibrary);
            var lCompass = QCompassEntrance.QCompassEntranceCreate(
                lTurntable, lClock, lSeismographHost, lCompassPhrase: lOverturePhrase, lMilestone: lMilestone);
            var lFootageEntrance = LFootageEntrance.LFootageEntranceCreate(lConduct, lConductLibrary);
            var lWellspring = QWellspringEntrance.QWellspringEntranceCreate(
                lRover, lVitrine, lMissive, lFootageEntrance, lOverturePhrase);
            var lPreset = QPresetEntrance.QPresetEntranceCreate(lRover,
                LFormularyEntrance.LFormularyEntranceCreate(lConduct, lConductLibrary),
                lKiln, lFootageEntrance, lRigging, lOverturePhrase);
            var lAlmanac = QAlmanacEntrance.QAlmanacEntranceCreate(lNumeral, lTurntable, lOverturePhrase);
            var lRegimen = LRegimenEntrance.LRegimenEntranceCreate(lConduct, lConductLibrary);
            var lItinerary = LItineraryEntrance.LItineraryEntranceCreate(lConduct, lConductLibrary);
            var lWatchmanGate = LWatchmanEntrance.LWatchmanEntranceCreate(lConduct, lConductLibrary);
            var lWatchman = QWatchmanEntrance.QWatchmanEntranceCreate(lWatchmanGate, lWatchmanPhrase: lOverturePhrase);
            var lProcessing = QProcessingEntrance.QProcessingEntranceCreate(
                lRegimen, lItinerary, lWatchmanGate, lOverturePhrase, lMissive);
            var lMonocle = new QMonocleEntrance(lRegimen, lItinerary, lTurntable,
                QRosetteEntrance.QRosetteEntranceCreate(), lClock, lOverturePhrase, lIgnitionFlyleaf.Length > 0);
            var lVernier = QVernierEntrance.QVernierEntranceCreate(LTimecodeEntrance.LTimecodeEntranceCreate(),
                lNumeral, lTurntable, lClock, lEpisode, lMilestone, lSeismographHost, lVernierPhrase: lOverturePhrase);
            var lFlow = QFlowEntrance.QFlowEntranceCreate(lEpisode, lTurntable, lOverturePhrase);
            var lWeirHost = QWeirEntrance.QWeirEntranceCreate(lWeir, lRigging, lOverturePhrase);
            var lDeckingHost = QDeckingEntrance.QDeckingEntranceCreate(lOverturePhrase,
                lRoster, lStarter, lAlmanac, lProcessing, lPreset, lCovey, lWatchman, lMonocle,
                lVernier, lCompass, lVitrine, lLading, lLadder, lWellspring, lClinic, lFlow, lWeirHost);
            lWellspring.QWellspringNoticeAlteration += lBinnacle.QBinnacleNoticeSet;
            var lGantry = QGantryEntrance.QGantryEntranceCreate(lQuire, lMissive, lRigging,
                lOverturePhrase, lDeckingHost, lBinnacle.QBinnacleOrderUpdate, lBinnacle.QBinnacleOccupancyRead);
            _qIgnitionCasement.QCasementGuardSet(lGantry.QGantryCloseConfirm);
            lLading.QLadingPathAlteration += lProcessing.QProcessingFileSet;
            lLading.QLadingPathAlteration += lMonocle.QMonocleFileSet;
            lLading.QLadingSelectionAlteration += lWellspring.QWellspringEntranceSelect;
            lCovey.QCoveySelectionAlteration += lCoveyPath =>
            {
                if (!string.Equals(lWellspring.QWellspringPath, lCoveyPath, StringComparison.OrdinalIgnoreCase))
                    lWellspring.QWellspringEntranceSelect(lCoveyPath);
            };
            lFlow.QFlowEntranceAlteration += lLadder.QLadderSectionUpdate;
            lLadder.QLadderSectionAlteration += lVernier.QVernierSectionDraw;
            lVernier.QVernierNoticeAlteration += lVernierMessage =>
                lFlow.QFlowNoticeSet(nameof(QVernierEntrance), lVernierMessage);
            lCompass.QCompassNoticeAlteration += lCompassMessage =>
                lFlow.QFlowNoticeSet(nameof(QCompassEntrance), lCompassMessage);
            lLadder.QLadderNoticeAlteration += lLadderMessage =>
                lFlow.QFlowNoticeSet(nameof(QLadderEntrance), lLadderMessage);
            var lSpyglass = QSpyglassEntrance.QSpyglassEntranceCreate(
                _qIgnitionCasement, lTurntable, lCompass, lSeismographEntrance, lSkyline,
                QIgnitionAnnex.QIgnitionMonitorBuild(lOverturePhrase));
            lProcessing.QProcessingMonitorAlteration += lSpyglass.QSpyglassEntranceShow;
            lMonocle.QMonoclePreviewAlteration += (lMonocleTab, lMonocleEdit) =>
            {
                lVitrine.QVitrinePreviewApply(lSortie.LSortiePreviewRead(lMonocleTab));
                if (!lMonocleEdit)
                    _ = lSeismographEntrance.LSeismographEntranceStart(
                        lMonocleTab, LSeismographLane.LSeismographTreatedLane);
                var lMonocleSheet = lMonocleEdit ? lRegimen.LRegimenEntranceRead(lMonocleTab) : null;
                lProcessing.QProcessingEditUpdate(lMonocleTab, lMonocleSheet);
                if (lMonocleSheet is not null) lMonocle.QMonocleEditDraw(lMonocleTab, lMonocleSheet);
            };
            lProcessing.QProcessingPreviewAlteration += lProcessingTab =>
            {
                lVitrine.QVitrinePreviewApply(lSortie.LSortiePreviewRead(lProcessingTab));
                _ = lSeismographEntrance.LSeismographEntranceStart(
                    lProcessingTab, LSeismographLane.LSeismographTreatedLane);
                lProcessing.QProcessingEditUpdate(lProcessingTab, lMonocle.QMonocleCapabilityUpdate(lProcessingTab));
            };
            lProcessing.QProcessingStageAlteration +=
                (lProcessingTab, lProcessingKind, lProcessingStage, lProcessingFileList) =>
            {
                if (lProcessingKind == LQuireKind.LQuireKindDivision)
                {
                    lWatchman.QWatchmanCollapseSet(false);
                    lWatchman.QWatchmanEntranceDraw(lProcessingTab, lProcessingStage);
                }
                else
                {
                    lMonocle.QMonocleCollapseSet(false);
                    lMonocle.QMonocleStageApply(lProcessingTab, lProcessingStage,
                        lProcessingFileList, lProcessingKind == LQuireKind.LQuireKindAudio);
                }
            };
            lWatchman.QWatchmanAlteration += lProcessing.QProcessingSplitUpdate;
            lVitrine.QVitrineEntranceAlteration += lMonocle.QMonocleEntranceUpdate;
            lMonocle.QMonocleCollapseAlteration += lDeckingHost.QDeckingInspectorSet;
            lClinic.QClinicCollapseAlteration += lDeckingHost.QDeckingFixSet;
            lLading.QLadingCollapseAlteration += lDeckingHost.QDeckingFileSet;
            var lFrontage = QFrontageEntrance.QFrontageEntranceCreate(_qIgnitionCasement,
                new QFrontagePart(lSigil, lGantry, lDeckingHost, lBinnacle, lKeymapEntrance),
                lOverturePhrase, lOvertureFault);
            void QIgnitionPaletteApply(string lIgnitionKey)
            {
                LSpectrumColorsReply lIgnitionReply = lSpectrum.LSpectrumColorsRead(lIgnitionKey);
                IReadOnlyList<string> lIgnitionPalette =
                    lIgnitionReply.LSpectrumPresence ? lIgnitionReply.LSpectrumColors : [];
                lVernier.QVernierPaletteApply(lIgnitionPalette); lLadder.QLadderPaletteApply(lIgnitionPalette);
            }
            void QIgnitionOptionApply(LTroupeSnapshot lTroupeSnapshot)
            {
                QIgnitionPaletteApply(lTroupeSnapshot.LTroupeSectionPalette);
                lVernier.QVernierOptionApply(lTroupeSnapshot.LTroupeWheelMode, lTroupeSnapshot.LTroupeDragMode,
                    lTroupeSnapshot.LTroupeTimelineOrder, lTroupeSnapshot.LTroupeFramePixels,
                    lTroupeSnapshot.LTroupeFrameDelay);
                lCompass.QCompassOptionApply(lTroupeSnapshot.LTroupeVolumeMode, lTroupeSnapshot.LTroupeVolumeDefault);
                lVitrine.QVitrineOptionApply(lTroupeSnapshot.LTroupePreviewEngine, lTroupeSnapshot.LTroupeAutoplay);
                lSeismographHost.QSeismographOptionApply(lTroupeSnapshot.LTroupeWaveDefault);
                lBinnacle.QBinnacleOptionApply(lTroupeSnapshot.LTroupeConfirmation);
            }
            if (lTroupeStartup.LTroupePresence) { QIgnitionOptionApply(lTroupeStartup.LTroupeSnapshot); }
            else { QIgnitionPaletteApply(string.Empty); }
            lVernier.QVernierVolumeAlteration += lCompass.QCompassVolumeAdjust;
            lVernier.QVernierDragAlteration += lCompass.QCompassDragApply;
            lVitrine.QVitrinePlaybackAlteration += lCompass.QCompassPlaybackStart;
            lTroupe.QTroupeSnapshotAlteration += QIgnitionOptionApply;
            lTroupe.QTroupePaletteAlteration += QIgnitionPaletteApply;
            lTroupe.QTroupeOrientationAlteration += lTroupeRow =>
            { lFrontage.QFrontageOrientationApply(lTroupeRow); lGantry.QGantryOrientationSet(lTroupeRow); };
            bool lIgnitionRetention = false;
            lOvertureSink = lFrontage.QFrontageNoticeCreate(lClock, lMissive, lQuire, lEpisode,
                lRoundsman, lRoster, lSortie, lStarter, lLading, lCovey, lDeckingHost, lBinnacle, lKiln, lLadder,
                lClinic, lVitrine, lCompass, lFootageEntrance, lWellspring, lPreset, lAlmanac, lFlow, lVernier,
                lMonocle, lSpyglass, lWatchman, lProcessing, lTroupe,
                out Action lFrontageSelection);
            if (lIgnitionOrder.QIgnitionArgument.Length > 0)
            {
                LQuireResult lOvertureResult = lQuire.LQuireEntranceAdd(LQuireKind.LQuireKindDivision);
                if (lOvertureResult.LQuireVerdict != LQuireVerdict.LQuireAcceptance
                    || lLadingEntrance.LLadingEntranceAdd(lOvertureResult.LQuireIdentity,
                        lIgnitionOrder.QIgnitionArgument).LLadingVerdict != LLadingVerdict.LLadingAcceptance)
                    LIgnitionEntrance.LIgnitionNoticeShow(lOverturePhrase("Tab.Fault.Unknown"));
            }
            else if (lTroupeStartup.LTroupePresence)
                lIgnitionRetention = QIgnitionStartupApply(lTroupeStartup.LTroupeSnapshot,
                    lQuire, lDiorama, lLadingEntrance, lFootageEntrance, lOverturePhrase, lDeckingHost);
            lSeismographHost.QSeismographEntranceOpen(); lFrontage.QFrontageEntranceOpen();
            lColophon.QColophonEntranceOpen(); lDeckingHost.QDeckingEntranceOpen(QIgnitionDispatchRun);
            lTroupe.QTroupeEntranceOpen();
            Action lKeymapDetachment = lKeymapEntrance.QKeymapRouterAttach(new(
                () => { lKeymapEntrance.QKeymapEntranceShow(); return true; },
                () => { lCompass.QCompassEntranceToggle(); return true; },
                lQuire.LQuireEntranceClear, lFlow.QFlowEntranceUndo, lFlow.QFlowEntranceRedo,
                () => QIgnitionTabClear(lQuire, lLadingEntrance, lFootageEntrance, lLading),
                () => lVernier.QVernierZoomApply(1), () => lVernier.QVernierZoomApply(-1),
                () => lCompass.QCompassPositionSeek(LMilestoneDirection.LMilestonePreviousDirection),
                () => lCompass.QCompassPositionSeek(LMilestoneDirection.LMilestoneNearestDirection),
                () => lCompass.QCompassPositionSeek(LMilestoneDirection.LMilestoneNextDirection),
                lFlow.QFlowEntranceAdd, lFlow.QFlowEntranceStart, lFlow.QFlowEntranceDivide,
                lFlow.QFlowEndSet, lFlow.QFlowEntranceRemove, lLadder.QLadderEditorOpen));
            try
            {
                lFrontageSelection(); lIgnitionShowAction();
                int lIgnitionExitCode = lIgnitionRunAction();
                if (lIgnitionRetention && lIgnitionExitCode == 0
                    && QIgnitionAnnex.QIgnitionNoticeRead(
                        lDiorama.LDioramaStartupSave(lDeckingHost.QDeckingLayoutRead()), lOverturePhrase)
                        is { } lIgnitionNotice)
                    LIgnitionEntrance.LIgnitionNoticeShow(lIgnitionNotice);
                return lIgnitionExitCode;
            }
            finally
            {
                lKeymapDetachment(); lKeymapEntrance.QKeymapEntranceClose(); lLog.QLogEntranceClose();
                lTroupe.QTroupeEntranceClose(); lSpyglass.QSpyglassEntranceClose();
                lSeismographHost.QSeismographEntranceClose(); lDeckingHost.QDeckingEntranceClose();
                lRoundsman.QRoundsmanEntranceClose(); lColophon.QColophonEntranceClose();
                lFrontage.QFrontageEntranceClose();
            }
        }
        finally { _ = lTurntable.LTurntableEntranceClose(); }
    }
    private static bool QIgnitionStartupApply(LTroupeSnapshot lTroupeSnapshot, LQuireEntrance lQuire,
        LDioramaEntrance lDiorama, LLadingEntrance lLadingEntrance, LFootageEntrance lFootageEntrance,
        Func<string, string> lIgnitionPhrase, QDeckingEntrance lDeckingHost)
    {
        LDioramaPrepareReply lIgnitionStage = lDiorama.LDioramaStartupPrepare();
        LDioramaRestoreReply? lIgnitionOutcome = null;
        if (QIgnitionAnnex.QIgnitionModeCheck(lTroupeSnapshot.LTroupeStartupMode))
        {
            if (lIgnitionStage.LDioramaVerdict == LDioramaVerdict.LDioramaAcceptance)
                lDiorama.LDioramaTicketRelease(lIgnitionStage.LDioramaTicket);
            LQuireKind[] lIgnitionKinds = QIgnitionAnnex.QIgnitionTabsRead(lTroupeSnapshot.LTroupeStartupTabs);
            LQuireTitle[] lIgnitionTitles = lIgnitionKinds.Length > 0 ? lQuire.LQuireTitlesRead() : [];
            Guid lIgnitionTab = Guid.Empty;
            foreach (LQuireKind lIgnitionKind in lIgnitionKinds)
                if (lQuire.LQuireEntranceAdd(lIgnitionKind) is
                    { LQuireVerdict: LQuireVerdict.LQuireAcceptance } lIgnitionResult && lIgnitionTab == Guid.Empty)
                    lIgnitionTab = lIgnitionResult.LQuireIdentity;
            if (lIgnitionTab != Guid.Empty)
            {
                foreach (LQuireTitle lIgnitionItem in lIgnitionTitles)
                    _ = lQuire.LQuireEntranceClose(lIgnitionItem.LQuireIdentity, true);
                _ = lQuire.LQuireEntranceSelect(lIgnitionTab);
            }
        }
        else if (lIgnitionStage.LDioramaVerdict == LDioramaVerdict.LDioramaAcceptance)
            lIgnitionOutcome = lDiorama.LDioramaLoadApply(lIgnitionStage.LDioramaTicket);
        if (lIgnitionOutcome is { LDioramaAcceptance: true } lIgnitionHost)
            lDeckingHost.QDeckingLayoutApply(lIgnitionHost.LDioramaLayoutList);
        var lIgnitionNotice = QIgnitionAnnex.QIgnitionSceneRead(lIgnitionStage, lIgnitionOutcome, lIgnitionPhrase);
        if (lIgnitionNotice is not null) LIgnitionEntrance.LIgnitionNoticeShow(lIgnitionNotice);
        if (lTroupeSnapshot.LTroupeMediaStatus
            && lQuire.LQuireTitlesRead().FirstOrDefault(lIgnitionItem => lIgnitionItem.LQuireSelection)
                is { LQuireSelection: true } lIgnitionTitle
            && lLadingEntrance.LLadingBoardRead(lIgnitionTitle.LQuireIdentity) is
            { LLadingVerdict: LLadingVerdict.LLadingAcceptance, LLadingReadingEntries: [{ } lIgnitionEntry, ..] }
            && !string.IsNullOrWhiteSpace(lIgnitionEntry.LLadingRowPath))
            _ = lFootageEntrance.LFootageEntranceOpen(lIgnitionEntry.LLadingRowPath);
        return lIgnitionNotice is null;
    }
    private static bool QIgnitionTabClear(LQuireEntrance lQuire, LLadingEntrance lLadingEntrance,
        LFootageEntrance lFootageEntrance, QLadingEntrance lLading)
    {
        var lIgnitionTitle = lQuire.LQuireTitlesRead().FirstOrDefault(lIgnitionItem => lIgnitionItem.LQuireSelection);
        if (!lIgnitionTitle.LQuireSelection) return false;
        bool lIgnitionClearance = lLadingEntrance.LLadingEntranceClear(lIgnitionTitle.LQuireIdentity).LLadingVerdict
            == LLadingVerdict.LLadingAcceptance;
        lLading.QLadingEntranceUpdate();
        return lFootageEntrance.LFootageEntranceClose() == 1 || lIgnitionClearance;
    }
}

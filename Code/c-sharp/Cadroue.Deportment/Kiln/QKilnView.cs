using System.Globalization;
using Cadroue.Reception;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnView
{
    private static readonly string[] QKilnLocations =
        ["Same as source", "Subfolder", "Sibling", "Custom location"];

    private static readonly string[] QKilnCollisions =
        ["Overwrite", "Rename output", "Rename existing"];

    private static readonly string[] QKilnSoundSpeeds =
        ["", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];

    internal static void QKilnDraftApply(
        QKilnEntrance qKilnEntrance, LBlueprintReading lKilnDraft, Func<string, string> lKilnWord)
    {
        bool lKilnLocationFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnLocationList,
            QKilnPanel.QKilnListBuild(lKilnWord, lKilnDraft.LBlueprintLocation, QKilnLocations, true));
        bool lKilnContainerFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnContainerList,
            QKilnPanel.QKilnListBuild(
                lKilnWord, lKilnDraft.LBlueprintContainer, ["Same as source", .. lKilnDraft.LBlueprintContainerList]));
        bool lKilnSourceExtension = lKilnDraft.LBlueprintExtensionList.All(string.IsNullOrEmpty);
        bool lKilnExtensionFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnExtensionList,
            QKilnPanel.QKilnListBuild(
                lKilnWord,
                lKilnDraft.LBlueprintExtension,
                lKilnDraft.LBlueprintExtensionList,
                lKilnSource: lKilnSourceExtension));
        bool lKilnCollisionFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnCollisionList,
            QKilnPanel.QKilnListBuild(lKilnWord, lKilnDraft.LBlueprintCollision, QKilnCollisions));

        LBlueprintVideo lKilnVideo = lKilnDraft.LBlueprintVideo;
        LBlueprintAudio lKilnAudio = lKilnDraft.LBlueprintAudio;
        bool lKilnCoderFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnPictureList, QKilnPanel.QKilnCoderBuild(true, lKilnVideo.LBlueprintEncoder));
        bool lKilnAudioFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnSoundList, QKilnPanel.QKilnCoderBuild(false, lKilnAudio.LBlueprintEncoder));
        bool lKilnPictureFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnPictureOption, lKilnDraft.LBlueprintVideoList, StringComparer.Ordinal);
        bool lKilnSoundFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnSoundOption, lKilnDraft.LBlueprintAudioList, StringComparer.Ordinal);
        bool lKilnSpeedFlag = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnSpeedList,
            QKilnPanel.QKilnListBuild(lKilnWord, lKilnAudio.LBlueprintSpeed, QKilnSoundSpeeds));
        QKilnOption[] lKilnTunes = QKilnGuide.QKilnTuneBuild(lKilnVideo.LBlueprintEncoder);
        _ = QKilnPanel.QKilnCollectionSync(qKilnEntrance.QKilnTuneList, lKilnTunes);
        if (lKilnTunes.FirstOrDefault() is { } lKilnFirstTune
            && !lKilnTunes.Any(lKilnItem => string.Equals(
                lKilnItem.QKilnOptionKey, qKilnEntrance.QKilnTune, StringComparison.Ordinal)))
        {
            qKilnEntrance.QKilnTune = lKilnFirstTune.QKilnOptionKey;
        }

        string lKilnWidth = lKilnVideo.LBlueprintWidthPresence
            ? lKilnVideo.LBlueprintWidth.ToString(CultureInfo.InvariantCulture)
            : string.Empty;
        string lKilnHeight = lKilnVideo.LBlueprintHeightPresence
            ? lKilnVideo.LBlueprintHeight.ToString(CultureInfo.InvariantCulture)
            : string.Empty;
        int lKilnPosition = Enumerable.Range(0, 6)
            .FirstOrDefault(lKilnTier => QKilnScale.QKilnTierRead(lKilnTier) == (lKilnWidth, lKilnHeight), 6);
        string lKilnTierHint = lKilnPosition == 0 ? lKilnWord("Encoder.Video.Notice.SizeSource") : string.Empty;
        string lKilnFramerate = lKilnVideo.LBlueprintFramerate;
        double lKilnNumber = QKilnScale.QKilnFramerateRead(lKilnFramerate);
        string lKilnRateHint = lKilnFramerate.Length == 0 ? lKilnWord("Encoder.Video.Notice.FpsSource") : string.Empty;

        int lKilnSpeedIndex = QKilnScale.QKilnSpeedFind(lKilnVideo.LBlueprintSpeed);
        string lKilnQualityCaption = QKilnGuide.QKilnRateResolve(lKilnVideo.LBlueprintRate, true, lKilnWord);
        string lKilnQualityHint = QKilnGuide.QKilnNoticeRead(lKilnVideo.LBlueprintRate, true, lKilnWord);
        string lKilnCoderNotice = QKilnGuide.QKilnHintRead(lKilnVideo.LBlueprintEncoder, true);
        string lKilnSpeedCaption = QKilnGuide.QKilnSpeedResolve(lKilnVideo.LBlueprintEncoder);
        string lKilnBitrateCaption = QKilnGuide.QKilnRateResolve(lKilnAudio.LBlueprintRate, false, lKilnWord);
        string lKilnBitrateHint = QKilnGuide.QKilnNoticeRead(lKilnAudio.LBlueprintRate, false, lKilnWord);
        string lKilnAudioNotice = QKilnGuide.QKilnHintRead(lKilnAudio.LBlueprintEncoder, false);
        (bool lKilnAudioSpeed, string lKilnAudioCaption) = QKilnGuide.QKilnAudioResolve(lKilnAudio.LBlueprintEncoder);

        string lKilnPictureNotice = lKilnVideo.LBlueprintMode switch
        {
            LBlueprintStreamMode.LBlueprintModeCopying => lKilnWord("Encoder.Video.Notice.Copied"),
            LBlueprintStreamMode.LBlueprintModeExclusion => lKilnWord("Encoder.Video.Notice.Excluded"),
            _ => string.Empty,
        };
        string lKilnSoundNotice = !lKilnAudio.LBlueprintInclusion
            || lKilnAudio.LBlueprintMode == LBlueprintStreamMode.LBlueprintModeExclusion
            ? lKilnWord("Encoder.Audio.Notice.Excluded")
            : lKilnAudio.LBlueprintMode == LBlueprintStreamMode.LBlueprintModeCopying
                ? lKilnWord("Encoder.Audio.Notice.Copied")
                : string.Empty;

        string lKilnSample = lKilnAudio.LBlueprintSamplePresence
            ? lKilnAudio.LBlueprintSample.ToString(CultureInfo.InvariantCulture)
            : string.Empty;
        int lKilnSampleIndex = QKilnScale.QKilnSampleFind(lKilnSample);
        string lKilnSampleHint = lKilnSample.Length == 0
            ? lKilnWord("Encoder.Audio.Notice.SampleSource")
            : string.Empty;

        int lKilnChannelIndex = QKilnScale.QKilnChannelFind(lKilnAudio.LBlueprintChannel);
        string lKilnChannelReadout = lKilnChannelIndex == 0
            ? lKilnWord("Encoder.Sample.Source")
            : QKilnScale.QKilnChannelRead(lKilnChannelIndex);
        string lKilnChannelHint = lKilnChannelIndex == 0
            ? lKilnWord("Encoder.Audio.Notice.ChannelSource")
            : string.Empty;

        qKilnEntrance.QKilnState = new QKilnState(
            lKilnWord(lKilnDraft.LBlueprintLocation switch
            {
                "Subfolder" => "Encoder.Location.SubfolderStatus",
                "Sibling" => "Encoder.Location.SiblingStatus",
                "Custom location" or "Custom folder" => "Encoder.Location.CustomStatus",
                "Same as source" or "Source folder" => "Encoder.Location.Source",
                _ => "Encoder.Refusal.Location",
            }),
            lKilnWord(lKilnDraft.LBlueprintLocation == "Subfolder"
                ? "Encoder.Field.Output.Subfolder"
                : lKilnDraft.LBlueprintLocation == "Sibling"
                    ? "Encoder.Location.Sibling"
                    : "Terms.Folder"),
            lKilnDraft.LBlueprintLocation is not ("Same as source" or "Source folder"),
            lKilnDraft.LBlueprintLocation is "Custom location" or "Custom folder",
            !lKilnDraft.LBlueprintFormatIssue
                ? string.Empty
                : lKilnDraft.LBlueprintExtensionList.Length == 0
                    ? string.Format(
                        CultureInfo.CurrentCulture,
                        lKilnWord("Encoder.Format.Issue.Container"),
                        lKilnDraft.LBlueprintContainer)
                    : string.Format(
                        CultureInfo.CurrentCulture,
                        lKilnWord("Encoder.Format.Issue.Extension"),
                        lKilnDraft.LBlueprintExtension,
                        lKilnDraft.LBlueprintContainer),
            lKilnWord(lKilnDraft.LBlueprintCollision == "Rename existing"
                ? "Encoder.Field.Output.SuffixSource"
                : "Encoder.Field.Output.SuffixOutput"),
            lKilnDraft.LBlueprintCollision != "Overwrite",
            lKilnVideo.LBlueprintMode == LBlueprintStreamMode.LBlueprintModeConversion,
            lKilnQualityCaption,
            lKilnQualityHint,
            lKilnCoderNotice,
            lKilnSpeedCaption,
            QKilnScale.QKilnSpeedFormat(lKilnSpeedIndex),
            lKilnTunes.Length > 0,
            QKilnScale.QKilnTierFormat(lKilnPosition, lKilnWord),
            lKilnTierHint,
            lKilnPosition != 0,
            lKilnWidth.Length == 0,
            lKilnHeight.Length == 0,
            lKilnWord(lKilnVideo.LBlueprintReactivity
                ? "Encoder.Video.Field.AxisX"
                : "Encoder.Video.Field.Width"),
            lKilnWord(lKilnVideo.LBlueprintReactivity
                ? "Encoder.Video.Field.AxisY"
                : "Encoder.Video.Field.Height"),
            lKilnFramerate.Length == 0,
            lKilnRateHint,
            lKilnPictureNotice,
            lKilnAudio.LBlueprintInclusion,
            lKilnAudio.LBlueprintInclusion
                && lKilnAudio.LBlueprintMode == LBlueprintStreamMode.LBlueprintModeConversion,
            lKilnBitrateCaption,
            lKilnBitrateHint,
            lKilnAudioNotice,
            lKilnAudioSpeed,
            lKilnAudioCaption,
            lKilnSample.Length == 0,
            lKilnSampleHint,
            lKilnChannelReadout,
            lKilnChannelHint,
            lKilnSoundNotice);

        if (!qKilnEntrance.QKilnPatternEdit)
        {
            qKilnEntrance.QKilnFieldSync(0, lKilnDraft.LBlueprintPattern, nameof(QKilnEntrance.QKilnPattern));
            qKilnEntrance.QKilnPartUpdate();
        }
        qKilnEntrance.QKilnFieldSync(
            1, lKilnDraft.LBlueprintContainer, nameof(QKilnEntrance.QKilnContainer), lKilnContainerFlag);
        qKilnEntrance.QKilnFieldSync(
            2, lKilnDraft.LBlueprintExtension, nameof(QKilnEntrance.QKilnExtension), lKilnExtensionFlag);
        qKilnEntrance.QKilnFieldSync(
            3, lKilnDraft.LBlueprintCollision, nameof(QKilnEntrance.QKilnCollision), lKilnCollisionFlag);
        qKilnEntrance.QKilnFieldSync(4, lKilnDraft.LBlueprintSuffix, nameof(QKilnEntrance.QKilnSuffix));
        qKilnEntrance.QKilnFieldSync(
            5, lKilnDraft.LBlueprintLocation, nameof(QKilnEntrance.QKilnLocationMode), lKilnLocationFlag);
        qKilnEntrance.QKilnFieldSync(6, lKilnDraft.LBlueprintFolder, nameof(QKilnEntrance.QKilnFolderPath));

        string lKilnLayout = string.IsNullOrWhiteSpace(lKilnVideo.LBlueprintLayout)
            ? "Auto"
            : lKilnVideo.LBlueprintLayout;
        qKilnEntrance.QKilnFieldSync(
            8, QKilnModeRead(lKilnVideo.LBlueprintMode), nameof(QKilnEntrance.QKilnPictureMode));
        qKilnEntrance.QKilnFieldSync(
            9, QKilnCoderMatch(qKilnEntrance.QKilnPictureList, lKilnVideo.LBlueprintEncoder),
            nameof(QKilnEntrance.QKilnPictureCoder), lKilnCoderFlag);
        qKilnEntrance.QKilnFieldSync(
            10, lKilnVideo.LBlueprintRate, nameof(QKilnEntrance.QKilnPictureRate), lKilnPictureFlag);
        qKilnEntrance.QKilnFieldSync(11, lKilnVideo.LBlueprintQuality, nameof(QKilnEntrance.QKilnPictureQuality));
        qKilnEntrance.QKilnFieldSync(
            13, QKilnGuide.QKilnSourceRead(lKilnWidth, lKilnWord), nameof(QKilnEntrance.QKilnWidth));
        qKilnEntrance.QKilnFieldSync(
            14, QKilnGuide.QKilnSourceRead(lKilnHeight, lKilnWord), nameof(QKilnEntrance.QKilnHeight));
        qKilnEntrance.QKilnFieldSync(
            15, QKilnGuide.QKilnSourceRead(lKilnFramerate, lKilnWord), nameof(QKilnEntrance.QKilnFramerateValue));
        qKilnEntrance.QKilnFieldSync(
            16, QKilnOptionMatch(qKilnEntrance.QKilnPixelList, lKilnLayout),
            nameof(QKilnEntrance.QKilnPixelLayout));

        qKilnEntrance.QKilnFieldSync(
            18, QKilnModeRead(lKilnAudio.LBlueprintMode), nameof(QKilnEntrance.QKilnSoundMode));
        qKilnEntrance.QKilnFieldSync(
            19, QKilnCoderMatch(qKilnEntrance.QKilnSoundList, lKilnAudio.LBlueprintEncoder),
            nameof(QKilnEntrance.QKilnSoundCoder), lKilnAudioFlag);
        qKilnEntrance.QKilnFieldSync(
            20, lKilnAudio.LBlueprintRate, nameof(QKilnEntrance.QKilnSoundRate), lKilnSoundFlag);
        qKilnEntrance.QKilnFieldSync(21, lKilnAudio.LBlueprintQuality, nameof(QKilnEntrance.QKilnSoundQuality));
        qKilnEntrance.QKilnFieldSync(
            22, lKilnAudio.LBlueprintSpeed, nameof(QKilnEntrance.QKilnSoundSpeed), lKilnSpeedFlag);
        qKilnEntrance.QKilnFieldSync(
            23, QKilnGuide.QKilnSourceRead(lKilnSample, lKilnWord), nameof(QKilnEntrance.QKilnSampleRate));

        string lKilnStreamKey = lKilnAudio.LBlueprintInclusion
            ? (qKilnEntrance.QKilnSoundStream == "all" ? "all" : "first")
            : "exclude";
        qKilnEntrance.QKilnScaleSync(
            lKilnPosition == 6 ? 6 : 5,
            lKilnPosition,
            lKilnVideo.LBlueprintReactivity,
            Math.Max(120, lKilnNumber),
            lKilnNumber,
            lKilnStreamKey);
        qKilnEntrance.QKilnScaleWrite(
            11, QKilnScale.QKilnQualityRead(lKilnVideo.LBlueprintQuality, QKilnScale.QKilnQualityLimit),
            nameof(QKilnEntrance.QKilnQualityScale));
        qKilnEntrance.QKilnScaleWrite(12, lKilnSpeedIndex, nameof(QKilnEntrance.QKilnSpeedScale));
        qKilnEntrance.QKilnScaleWrite(
            13, QKilnScale.QKilnDimensionRead(lKilnWidth), nameof(QKilnEntrance.QKilnWidthScale));
        qKilnEntrance.QKilnScaleWrite(
            14, QKilnScale.QKilnDimensionRead(lKilnHeight), nameof(QKilnEntrance.QKilnHeightScale));
        qKilnEntrance.QKilnScaleWrite(
            21, QKilnScale.QKilnQualityRead(lKilnAudio.LBlueprintQuality, QKilnScale.QKilnBitrateLimit),
            nameof(QKilnEntrance.QKilnBitrateScale));
        qKilnEntrance.QKilnScaleWrite(23, lKilnSampleIndex, nameof(QKilnEntrance.QKilnSampleScale));
        qKilnEntrance.QKilnScaleWrite(24, lKilnChannelIndex, nameof(QKilnEntrance.QKilnChannelScale));
    }

    internal static void QKilnResultApply(
        QKilnEntrance qKilnEntrance,
        byte lKilnStream,
        LBlueprintTrialReading lKilnTrial,
        ulong lKilnRevision,
        Func<string, string> lKilnWord,
        bool lKilnDetailFlag,
        QKilnResult qKilnResult)
    {
        bool lKilnRunning = lKilnTrial.LBlueprintRunning;
        bool lKilnCurrent = lKilnTrial.LBlueprintPresence && lKilnTrial.LBlueprintRevisionPresence
            && lKilnTrial.LBlueprintRevision == lKilnRevision && !lKilnRunning;
        bool lKilnCompletion = lKilnCurrent && lKilnTrial.LBlueprintRows.Length > 0;
        bool lKilnHistory = lKilnCurrent && (lKilnTrial.LBlueprintFailure || lKilnTrial.LBlueprintCancellation);
        bool lKilnFailure = lKilnCurrent && (lKilnHistory || !lKilnCompletion
            || lKilnTrial.LBlueprintRows.Any(lKilnRow => !lKilnRow.LBlueprintSuccess));
        string lKilnStatus = lKilnWord(lKilnTrial.LBlueprintVerdict != LBlueprintVerdict.LBlueprintAcceptance
            ? "Encoder.Refusal.Unavailability"
            : lKilnRunning ? "Encoder.Verification.Checking"
            : lKilnCurrent && lKilnTrial.LBlueprintCancellation ? "Roster.State.Cancelled"
            : lKilnCurrent && lKilnTrial.LBlueprintFailure ? "Terms.Failed"
            : lKilnFailure ? "Encoder.Verification.Unavailable"
            : lKilnCompletion ? "Encoder.Verification.Available"
            : "Encoder.Verification.NotRun");

        QKilnStatus lKilnSummary = new(
            !lKilnRunning,
            lKilnCompletion,
            lKilnRunning,
            lKilnFailure ? lKilnStatus : string.Empty);
        if (lKilnStream == 0) { qKilnEntrance.QKilnPictureStatus = lKilnSummary; }
        else { qKilnEntrance.QKilnSoundStatus = lKilnSummary; }

        if (!lKilnDetailFlag) { return; }

        string lKilnNotice = lKilnCompletion && lKilnHistory
            ? $"{lKilnStatus} — {lKilnWord("Action.All.DetailPrevious")} {lKilnWord("Encoder.Button.Result")}"
            : string.Empty;
        string lKilnDetailLabel = lKilnWord("Encoder.Verification.Details");
        QKilnRow[] lKilnRows = lKilnCompletion
            ? lKilnTrial.LBlueprintRows
                .Select(lKilnRow => QKilnRowBuild(lKilnRow, lKilnWord, lKilnDetailLabel)).ToArray()
            : [];
        qKilnResult.QKilnResultUpdate(
            lKilnWord(lKilnStream == 0 ? "Encoder.Verification.VideoTitle" : "Encoder.Verification.AudioTitle"),
            lKilnWord("Encoder.Verification.Close"),
            lKilnWord("Encoder.Verification.Family"),
            lKilnWord("Encoder.Verification.Encoder"),
            lKilnWord("Encoder.Verification.Status"),
            lKilnNotice,
            lKilnStatus,
            lKilnRows);
    }

    private static QKilnRow QKilnRowBuild(
        LBlueprintTrialRow lKilnRow, Func<string, string> lKilnWord, string lKilnDetailLabel)
    {
        string lKilnDetail = lKilnRow.LBlueprintDetail.Trim();
        bool lKilnDetailState = lKilnDetail.Length > 0
            && !(lKilnRow.LBlueprintSuccess
                && string.Equals(lKilnDetail, "exit 0", StringComparison.OrdinalIgnoreCase));
        return new QKilnRow(
            lKilnRow.LBlueprintFamily,
            lKilnRow.LBlueprintEncoder,
            lKilnRow.LBlueprintSuccess,
            lKilnWord(lKilnRow.LBlueprintSuccess
                ? "Encoder.Verification.Available"
                : "Encoder.Verification.Unavailable"),
            lKilnDetailState ? lKilnDetail : string.Empty,
            lKilnDetailState,
            lKilnDetailLabel);
    }

    internal static string QKilnStreamResolve(LBlueprintVerdict lKilnVerdict, Func<string, string> lKilnWord) =>
        lKilnWord(lKilnVerdict switch
        {
            LBlueprintVerdict.LBlueprintReasonRunning => "Encoder.Rejection.Running",
            LBlueprintVerdict.LBlueprintReasonKey => "Encoder.Fault.Draft",
            LBlueprintVerdict.LBlueprintReasonStorage => "Action.Cause.Unavailability",
            _ => "Encoder.Verification.Unavailable",
        });

    internal static string QKilnFaultRead(LBlueprintVerdict lKilnVerdict, Func<string, string> lKilnWord) =>
        lKilnWord(lKilnVerdict switch
        {
            LBlueprintVerdict.LBlueprintReasonKey => "Encoder.Fault.Draft",
            LBlueprintVerdict.LBlueprintReasonStorage => "Action.Cause.Unavailability",
            LBlueprintVerdict.LBlueprintReasonExhaustion => "Encoder.Refusal.Ceiling",
            LBlueprintVerdict.LBlueprintReasonWorker => "Encoder.Verification.Unavailable",
            LBlueprintVerdict.LBlueprintReasonEmptiness => "Encoder.Refusal.Emptiness",
            LBlueprintVerdict.LBlueprintReasonExtension => "Encoder.Refusal.Extension",
            LBlueprintVerdict.LBlueprintReasonLocation => "Encoder.Refusal.Location",
            LBlueprintVerdict.LBlueprintReasonTab => "Encoder.Refusal.Tab",
            LBlueprintVerdict.LBlueprintReasonCatalogue => "Encoder.Refusal.Catalogue",
            LBlueprintVerdict.LBlueprintReasonAbsence => "Encoder.Refusal.Absence",
            LBlueprintVerdict.LBlueprintReasonSelection => "Encoder.Refusal.Selection",
            LBlueprintVerdict.LBlueprintReasonFixity => "Encoder.Refusal.Fixity",
            LBlueprintVerdict.LBlueprintReasonStaleness => "Encoder.Refusal.Staleness",
            LBlueprintVerdict.LBlueprintReasonUnavailability => "Encoder.Refusal.Unavailability",
            LBlueprintVerdict.LBlueprintReasonContainer => "Encoder.Refusal.Container",
            LBlueprintVerdict.LBlueprintReasonSize => "Encoder.Refusal.Size",
            LBlueprintVerdict.LBlueprintReasonFramerate => "Encoder.Refusal.Framerate",
            LBlueprintVerdict.LBlueprintReasonSample => "Encoder.Refusal.Sample",
            LBlueprintVerdict.LBlueprintReasonRunning => "Encoder.Rejection.Running",
            _ => "Encoder.Notice.Review",
        });

    private static string QKilnModeRead(LBlueprintStreamMode lKilnMode) => lKilnMode switch
    {
        LBlueprintStreamMode.LBlueprintModeCopying => "copy",
        LBlueprintStreamMode.LBlueprintModeConversion => "encode",
        _ => "exclude",
    };

    private static string QKilnCoderMatch(IEnumerable<QKilnCoder> lKilnItems, string lKilnValue) =>
        lKilnItems.FirstOrDefault(lKilnItem =>
            string.Equals(lKilnItem.QKilnCoderKey, lKilnValue, StringComparison.OrdinalIgnoreCase))?.QKilnCoderKey
        ?? lKilnValue;

    private static string QKilnOptionMatch(IEnumerable<QKilnOption> lKilnItems, string lKilnValue) =>
        lKilnItems.FirstOrDefault(lKilnItem =>
            string.Equals(lKilnItem.QKilnOptionKey, lKilnValue, StringComparison.OrdinalIgnoreCase))?.QKilnOptionKey
        ?? lKilnValue;
}

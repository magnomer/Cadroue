using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QRosterOverview
{
    internal static List<QRosterDetail> QRosterDetailBuild(
        LHeadcountDetail? qRosterDetail, Func<string, string> qRosterPhrase, QIgnitionFaultReader qRosterFault)
    {
        List<QRosterDetail> qRosterItems = [];
        switch (qRosterDetail)
        {
            case LHeadcountJob qRosterLine:
                QRosterLineAppend(qRosterItems, qRosterLine, qRosterPhrase, qRosterFault);
                break;
            case LHeadcountBatch qRosterBatch:
                QRosterBatchAppend(qRosterItems, qRosterBatch, qRosterPhrase);
                break;
        }

        return qRosterItems;
    }

    internal static void QRosterDetailsSync(
        ObservableCollection<QRosterDetail> qRosterTarget, List<QRosterDetail> qRosterSource)
    {
        int qRosterIndex = 0;
        foreach (QRosterDetail qRosterItem in qRosterSource)
        {
            if (qRosterTarget.ElementAtOrDefault(qRosterIndex) is { } qRosterCurrent)
            {
                if (!QRosterDetailMatch(qRosterCurrent, qRosterItem))
                {
                    qRosterTarget.RemoveAt(qRosterIndex);
                    qRosterTarget.Insert(qRosterIndex, qRosterItem);
                }
            }
            else
            { qRosterTarget.Add(qRosterItem); }

            qRosterIndex++;
        }

        while (qRosterTarget.Count > qRosterSource.Count)
        { qRosterTarget.RemoveAt(qRosterTarget.Count - 1); }
    }

    private static bool QRosterDetailMatch(QRosterDetail qRosterSubject, QRosterDetail qRosterCounterpart) =>
        qRosterSubject is QRosterLinkPair qRosterLeftPair && qRosterCounterpart is QRosterLinkPair qRosterRightPair
            ? qRosterLeftPair.QRosterSourceList.SequenceEqual(qRosterRightPair.QRosterSourceList)
              && qRosterLeftPair.QRosterOutputList.SequenceEqual(qRosterRightPair.QRosterOutputList)
            : Equals(qRosterSubject, qRosterCounterpart);

    private static string QRosterMessageRead(LHeadcountJob qRosterLine, QIgnitionFaultReader qRosterFault) =>
        qRosterLine.LHeadcountExit is { } qRosterExit
            ? qRosterFault(
                QIgnitionFaultMode.QIgnitionFaultSummary,
                qRosterExit.LHeadcountExitCode,
                qRosterExit.LHeadcountExitKey,
                qRosterExit.LHeadcountExitSymbol,
                qRosterExit.LHeadcountExitVisibility,
                qRosterLine.LHeadcountMessage)
            : qRosterLine.LHeadcountMessage;

    private static void QRosterLineAppend(
        List<QRosterDetail> qRosterItems, LHeadcountJob qRosterLine,
        Func<string, string> qRosterPhrase, QIgnitionFaultReader qRosterFault)
    {
        bool qRosterFailureFlag = qRosterLine.LHeadcountCondition == LHeadcountCondition.LHeadcountConditionFailure;
        string qRosterMessage = QRosterMessageRead(qRosterLine, qRosterFault);
        bool qRosterMessageFlag = !string.IsNullOrWhiteSpace(qRosterMessage);
        if (qRosterFailureFlag && qRosterMessageFlag)
        {
            qRosterItems.Add(new QRosterField(
                qRosterPhrase("Roster.Field.FailureReason"), qRosterMessage));
        }

        qRosterItems.Add(new QRosterHeading(qRosterPhrase("Roster.Section.Overview"), false));
        if (!string.IsNullOrWhiteSpace(qRosterLine.LHeadcountTab))
        { qRosterItems.Add(new QRosterHeading(qRosterLine.LHeadcountTab, true)); }

        QRosterMeterAppend(qRosterItems, qRosterLine.LHeadcountMeter, qRosterPhrase);
        QRosterSideAppend(qRosterItems, qRosterLine.LHeadcountSource, qRosterLine.LHeadcountOutput, qRosterPhrase);
        if (qRosterLine.LHeadcountSound
            || QRosterReading.QRosterSoundCheck(qRosterLine.LHeadcountSource)
            || QRosterReading.QRosterSoundCheck(qRosterLine.LHeadcountOutput))
        {
            QRosterSoundAppend(qRosterItems, qRosterLine.LHeadcountSource, qRosterLine.LHeadcountOutput, qRosterPhrase);
        }

        qRosterItems.Add(new QRosterLinkPair(
            QRosterLinksBuild(qRosterLine.LHeadcountSourceList, false, qRosterPhrase),
            QRosterLinksBuild(
                [qRosterLine.LHeadcountDestination],
                qRosterLine.LHeadcountCondition == LHeadcountCondition.LHeadcountPendingCondition,
                qRosterPhrase)));

        QRosterRecordAppend(
            qRosterItems, qRosterLine, !qRosterFailureFlag && qRosterMessageFlag, qRosterMessage, qRosterPhrase);
        QRosterEncodingAppend(
            qRosterItems, "Roster.Section.EncodingVideo", qRosterLine.LHeadcountVideo, qRosterPhrase);
        QRosterEncodingAppend(
            qRosterItems, "Roster.Section.EncodingAudio", qRosterLine.LHeadcountAudio, qRosterPhrase);
    }

    private static void QRosterBatchAppend(
        List<QRosterDetail> qRosterItems, LHeadcountBatch qRosterBatch, Func<string, string> qRosterPhrase)
    {
        qRosterItems.Add(new QRosterHeading(qRosterPhrase("Roster.Section.Overview"), false));
        qRosterItems.Add(new QRosterHeading(qRosterPhrase("Roster.Card.OverviewSubtitle"), false));
        QRosterMeterAppend(qRosterItems, qRosterBatch.LHeadcountMeter, qRosterPhrase);
        qRosterItems.Add(new QRosterComparison(
            qRosterPhrase("Roster.Section.Source"), qRosterPhrase("Roster.Section.Output")));
        if (qRosterBatch.LHeadcountSourceTotal.LHeadcountPresence != 0
            || qRosterBatch.LHeadcountOutputTotal.LHeadcountPresence != 0)
        {
            qRosterItems.Add(new QRosterComparison(
                qRosterBatch.LHeadcountSourceTotal.LHeadcountPresence != 0
                    ? QRosterReading.QRosterByteFormat(
                        qRosterBatch.LHeadcountSourceTotal.LHeadcountValue, qRosterPhrase)
                    : qRosterPhrase("Roster.Value.Unknown"),
                qRosterBatch.LHeadcountOutputTotal.LHeadcountPresence != 0
                    ? QRosterReading.QRosterByteFormat(
                        qRosterBatch.LHeadcountOutputTotal.LHeadcountValue, qRosterPhrase)
                    : qRosterPhrase("Roster.Value.Unknown")));
        }

        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterCountFormat(qRosterBatch.LHeadcountSourceList.Length, qRosterPhrase),
            QRosterReading.QRosterCountFormat(qRosterBatch.LHeadcountOutputList.Length, qRosterPhrase)));
        qRosterItems.Add(new QRosterLinkPair(
            QRosterLinksBuild(qRosterBatch.LHeadcountSourceList, false, qRosterPhrase),
            QRosterLinksBuild(qRosterBatch.LHeadcountOutputList, false, qRosterPhrase)));
    }

    private static void QRosterSideAppend(
        List<QRosterDetail> qRosterItems, LHeadcountSide qRosterSource, LHeadcountSide qRosterOutput,
        Func<string, string> qRosterPhrase)
    {
        qRosterItems.Add(new QRosterComparison(
            qRosterPhrase("Roster.Section.Source"), qRosterPhrase("Roster.Section.Output")));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterSizeFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterSizeFormat(qRosterOutput, qRosterPhrase)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterScaleFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterScaleFormat(qRosterOutput, qRosterPhrase)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterRateFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterRateFormat(qRosterOutput, qRosterPhrase)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterIntervalFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterIntervalFormat(qRosterOutput, qRosterPhrase)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterDurationFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterDurationFormat(qRosterOutput, qRosterPhrase)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterExtensionFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterExtensionFormat(qRosterOutput, qRosterPhrase)));
    }

    private static void QRosterSoundAppend(
        List<QRosterDetail> qRosterItems, LHeadcountSide qRosterSource, LHeadcountSide qRosterOutput,
        Func<string, string> qRosterPhrase)
    {
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterCodingFormat(qRosterSource),
            QRosterReading.QRosterCodingFormat(qRosterOutput)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterBitrateFormat(qRosterSource),
            QRosterReading.QRosterBitrateFormat(qRosterOutput)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterSamplerateFormat(qRosterSource),
            QRosterReading.QRosterSamplerateFormat(qRosterOutput)));
        qRosterItems.Add(new QRosterComparison(
            QRosterReading.QRosterLoudnessFormat(qRosterSource, qRosterPhrase),
            QRosterReading.QRosterLoudnessFormat(qRosterOutput, qRosterPhrase)));
    }

    private static void QRosterRecordAppend(
        List<QRosterDetail> qRosterItems, LHeadcountJob qRosterLine, bool qRosterMessageFlag,
        string qRosterMessage, Func<string, string> qRosterPhrase)
    {
        string qRosterOwner = QRosterWork.QRosterOwnerFormat(qRosterLine.LHeadcountKeeper, qRosterPhrase);
        qRosterItems.Add(new QRosterHeading(qRosterPhrase("Roster.Section.Record"), false));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Queued"),
            new DateTime(qRosterLine.LHeadcountCreation).ToString("yyyy-MM-dd HH:mm:ss")));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Started"),
            QRosterReading.QRosterStampFormat(qRosterLine.LHeadcountOnset, qRosterPhrase)));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Finished"),
            QRosterReading.QRosterStampFormat(qRosterLine.LHeadcountTerminus, qRosterPhrase)));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Attempts"), qRosterLine.LHeadcountAttemptNumber.ToString()));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Owner"), qRosterOwner.Length > 0 ? qRosterOwner : "-"));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.State"),
            QRosterReading.QRosterPhaseFormat(
                qRosterLine.LHeadcountCondition, qRosterLine.LHeadcountPhase, qRosterPhrase)));
        qRosterItems.Add(new QRosterField(
            qRosterPhrase("Roster.Field.Priority"),
            QRosterWork.QRosterPriorityFormat(qRosterLine.LHeadcountUrgency, qRosterPhrase)));
        if (qRosterMessageFlag)
        {
            qRosterItems.Add(new QRosterField(
                qRosterPhrase("Roster.Field.Message"), qRosterMessage));
        }
    }

    private static void QRosterMeterAppend(
        List<QRosterDetail> qRosterItems, LHeadcountMeter qRosterMeter, Func<string, string> qRosterPhrase)
    {
        if (qRosterMeter.LHeadcountRatio.LHeadcountPresence != 0)
        {
            qRosterItems.Add(new QRosterField(
                qRosterPhrase("Roster.Field.Ratio"),
                qRosterMeter.LHeadcountRatio.LHeadcountValue.ToString("P0")));
        }

        if (qRosterMeter.LHeadcountSpeed.LHeadcountPresence != 0)
        {
            qRosterItems.Add(new QRosterField(
                qRosterPhrase("Roster.Field.Speed"),
                $"{qRosterMeter.LHeadcountSpeed.LHeadcountValue / 1048576d:0.##} MiB/s"));
        }

        if (qRosterMeter.LHeadcountSpan.LHeadcountPresence != 0)
        {
            qRosterItems.Add(new QRosterField(
                qRosterPhrase("Roster.Field.Time"),
                QRosterReading.QRosterSpanFormat(TimeSpan.FromTicks(qRosterMeter.LHeadcountSpan.LHeadcountValue))));
        }
    }

    private static List<QRosterLink> QRosterLinksBuild(
        string[] qRosterFileList, bool qRosterPendingFlag, Func<string, string> qRosterPhrase)
    {
        string qRosterOpenTip = qRosterPhrase("Roster.Explorer.Tooltip");
        string qRosterPendingPrefix = qRosterPhrase("Roster.State.Pending");
        List<QRosterLink> qRosterLinks = [];
        foreach (string qRosterPath in qRosterFileList)
        {
            if (string.IsNullOrWhiteSpace(qRosterPath)) { continue; }
            qRosterLinks.Add(new QRosterLink(
                qRosterPath,
                qRosterPendingFlag ? $"{qRosterPendingPrefix} {qRosterPath}" : qRosterPath,
                !qRosterPendingFlag,
                $"{qRosterOpenTip} {qRosterPath}"));
        }

        return qRosterLinks;
    }

    private static void QRosterEncodingAppend(
        List<QRosterDetail> qRosterItems, string qRosterSectionKey, LHeadcountEncoding qRosterEncoding,
        Func<string, string> qRosterPhrase)
    {
        qRosterItems.Add(new QRosterHeading(qRosterPhrase(qRosterSectionKey), false));
        void QRosterPairAppend(string qRosterName, string qRosterValue)
        {
            if (!string.IsNullOrEmpty(qRosterValue))
            { qRosterItems.Add(new QRosterField(qRosterPhrase(qRosterName), qRosterValue)); }
        }

        string qRosterMode = string.IsNullOrEmpty(qRosterEncoding.LHeadcountStream)
            ? qRosterEncoding.LHeadcountMode
            : $"{qRosterEncoding.LHeadcountMode} ({qRosterEncoding.LHeadcountStream})";
        QRosterPairAppend("Roster.Field.Mode", qRosterMode);
        if (!qRosterEncoding.LHeadcountConversion) { return; }

        QRosterPairAppend("Roster.Field.Encoder", qRosterEncoding.LHeadcountEncoder);
        QRosterPairAppend("Roster.Field.RateControl", qRosterEncoding.LHeadcountControl);
        QRosterPairAppend("Roster.Field.Quality", qRosterEncoding.LHeadcountQuality);
        if (qRosterEncoding.LHeadcountSpeed.LHeadcountPresence != 0)
        { QRosterPairAppend("Roster.Field.SpeedPreset", qRosterEncoding.LHeadcountSpeed.LHeadcountValue); }

        QRosterPairAppend("Roster.Field.PixelFormat", qRosterEncoding.LHeadcountPixel);
        if (qRosterEncoding.LHeadcountExtraList.Length > 0)
        {
            QRosterPairAppend(
                "Roster.Field.Extras",
                string.Join("  ", qRosterEncoding.LHeadcountExtraList
                    .Select(qRosterPair => $"{qRosterPair.LHeadcountKey} {qRosterPair.LHeadcountValue}")));
        }

        QRosterPairAppend("Roster.Field.SampleRate", qRosterEncoding.LHeadcountSamplerate);
        QRosterPairAppend("Roster.Field.Channels", qRosterEncoding.LHeadcountChannels);
    }
}

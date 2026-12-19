using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QPresetTrackPart
{
    private static string QPresetTrackRead(Func<string, string> qPresetWord, LFootageVerdict qPresetReply) =>
        qPresetReply switch
        {
            LFootageVerdict.LFootageAcceptance => string.Empty,
            LFootageVerdict.LFootageReasonEmptiness => qPresetWord("ExportPreset.Track.Notice.Emptiness"),
            LFootageVerdict.LFootageReasonExclusion => qPresetWord("ExportPreset.Track.Notice.Exclusion"),
            LFootageVerdict.LFootageReasonStasis => qPresetWord("ExportPreset.Track.Notice.Stasis"),
            LFootageVerdict.LFootageRefusalAbsence => qPresetWord("ExportPreset.Track.Notice.Absence"),
            LFootageVerdict.LFootageRefusalStaleness => qPresetWord("ExportPreset.Track.Notice.Staleness"),
            LFootageVerdict.LFootageRefusalRule => qPresetWord("ExportPreset.Track.Notice.Rule"),
            _ => qPresetWord("ExportPreset.Refusal.Other"),
        };

    private static void QPresetTrackSync(
        ObservableCollection<QPresetTrack> qPresetTrackList,
        IReadOnlyList<LFootageTrack> qPresetItems,
        Func<string, string> qPresetWord,
        bool qPresetForce)
    {
        bool qPresetMatchFlag = qPresetTrackList.Count == qPresetItems.Count
            && qPresetTrackList.Zip(qPresetItems)
                .All(qPresetPair => qPresetPair.First.QPresetTrackIndex == qPresetPair.Second.LFootageTrackIndex);
        if (!qPresetMatchFlag)
        {
            qPresetTrackList.Clear();
            foreach (LFootageTrack qPresetItem in qPresetItems)
            {
                QPresetTrack qPresetTrack = new() { QPresetTrackIndex = qPresetItem.LFootageTrackIndex };
                QPresetTrackWrite(qPresetTrack, qPresetItem, qPresetWord, false);
                qPresetTrackList.Add(qPresetTrack);
            }

            return;
        }

        foreach ((QPresetTrack qPresetCurrent, LFootageTrack qPresetItem) in qPresetTrackList.Zip(qPresetItems))
        {
            QPresetTrackWrite(qPresetCurrent, qPresetItem, qPresetWord, qPresetForce);
        }
    }

    private static void QPresetTrackWrite(
        QPresetTrack qPresetTarget, LFootageTrack qPresetItem, Func<string, string> qPresetWord, bool qPresetForce)
    {
        string qPresetKind = qPresetWord(qPresetItem.LFootageTrackStream
            == LFootageStream.LFootageStreamVideo ? "Terms.Video" : "Terms.Audio");
        string qPresetCoding = qPresetItem.LFootageCodingPresence && qPresetItem.LFootageCoding.Length > 0
            ? qPresetItem.LFootageCoding
            : qPresetWord("ExportPreset.Track.CodecUnknown");
        qPresetTarget.QPresetTrackLabel = string.Format(
            qPresetWord(qPresetItem.LFootageTrackAvailability
                ? "ExportPreset.Track.Row" : "ExportPreset.Track.RowUnavailable"),
            qPresetItem.LFootageTrackIndex, qPresetKind, qPresetCoding);
        qPresetTarget.QPresetTrackAvailability = qPresetItem.LFootageTrackAvailability;
        qPresetTarget.QPresetTrackTip = qPresetItem.LFootageTrackAvailability
            ? null
            : qPresetWord("ExportPreset.Track.Unavailable");
        if (qPresetForce && qPresetTarget.QPresetTrackSelection == qPresetItem.LFootageTrackSelection)
        {
            qPresetTarget.QPresetTrackSelection = !qPresetItem.LFootageTrackSelection;
        }

        qPresetTarget.QPresetTrackSelection = qPresetItem.LFootageTrackSelection;
    }

    internal static ulong? QPresetTrackApply(
        QPresetEntrance qPresetEntrance, LFootageTrackReading qPresetReading,
        LFootageVerdict qPresetReply, Func<string, string> qPresetWord)
    {
        if (qPresetReading.LFootageVerdict != LFootageVerdict.LFootageAcceptance)
        {
            QPresetTrackClear(qPresetEntrance);
            qPresetEntrance.QPresetTrackNotice = QPresetTrackRead(qPresetWord, qPresetReading.LFootageVerdict);
            qPresetEntrance.QPresetTrackPresence = qPresetEntrance.QPresetTrackNotice.Length > 0;
            return null;
        }
        bool qPresetMultiplicity = qPresetReading.LFootageTrackList.Count(
                qPresetItem => qPresetItem.LFootageTrackStream == LFootageStream.LFootageStreamVideo) > 1
            || qPresetReading.LFootageTrackList.Count(
                qPresetItem => qPresetItem.LFootageTrackStream == LFootageStream.LFootageStreamAudio) > 1;
        if (qPresetReading.LFootageTrackInheritance
            && !qPresetMultiplicity
            && qPresetReply == LFootageVerdict.LFootageAcceptance)
        {
            QPresetTrackClear(qPresetEntrance);
            qPresetEntrance.QPresetTrackPresence = false;
            return qPresetReading.LFootageTrackOpening;
        }
        qPresetEntrance.QPresetTrackPresence = true;
        qPresetEntrance.QPresetTrackState = qPresetWord(qPresetReading.LFootageTrackInheritance
            ? "ExportPreset.Track.State.Preset" : "ExportPreset.Track.State.Custom");
        qPresetEntrance.QPresetResetAccess = !qPresetReading.LFootageTrackInheritance;
        QPresetTrackSync(qPresetEntrance.QPresetTrackList, qPresetReading.LFootageTrackList,
            qPresetWord, qPresetReply != LFootageVerdict.LFootageAcceptance);
        qPresetEntrance.QPresetTrackNotice = qPresetEntrance.QPresetTrackList.Count == 0
            ? qPresetWord("ExportPreset.Track.Notice.Empty")
            : QPresetTrackRead(qPresetWord, qPresetReply);
        return qPresetReading.LFootageTrackOpening;
    }

    internal static void QPresetTrackClear(QPresetEntrance qPresetEntrance)
    {
        qPresetEntrance.QPresetTrackList.Clear();
        (qPresetEntrance.QPresetTrackNotice, qPresetEntrance.QPresetTrackState, qPresetEntrance.QPresetResetAccess) =
            (string.Empty, string.Empty, false);
    }
}

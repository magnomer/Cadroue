using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QAlmanacEntrance : ObservableObject
{
    private readonly LNumeralEntrance _lAlmanacNumeral;
    private readonly LTurntableEntrance _lAlmanacTurntable;
    private readonly Func<string, string> _qAlmanacPhrase;
    private Action<Action>? _qAlmanacRunner;
    private bool _qAlmanacOpenFlag;
    private string _qAlmanacPath = string.Empty;
    private string _qAlmanacPreviewFault = string.Empty;

    [ObservableProperty] private string _qAlmanacNoticeWording = string.Empty;

    private QAlmanacEntrance(
        LNumeralEntrance lAlmanacNumeral, LTurntableEntrance lAlmanacTurntable, Func<string, string> qAlmanacPhrase) =>
        (_lAlmanacNumeral, _lAlmanacTurntable, _qAlmanacPhrase) =
        (lAlmanacNumeral, lAlmanacTurntable, qAlmanacPhrase);

    public ObservableCollection<QAlmanacChip> QAlmanacChipList { get; } = [];

    public static QAlmanacEntrance QAlmanacEntranceCreate(
        LNumeralEntrance lAlmanacNumeral, LTurntableEntrance lAlmanacTurntable, Func<string, string> qAlmanacPhrase) =>
        new(lAlmanacNumeral, lAlmanacTurntable, qAlmanacPhrase);

    public void QAlmanacEntranceOpen(Action<Action> qAlmanacRunner)
    {
        if (_qAlmanacOpenFlag) { return; }
        _qAlmanacRunner = qAlmanacRunner;
        _qAlmanacOpenFlag = true;
        _lAlmanacTurntable.LTurntableEntranceReadiness += QAlmanacTurnHandle;
        _lAlmanacTurntable.LTurntableEntranceAlteration += QAlmanacAlterationHandle;
        QAlmanacNoticeWording = _qAlmanacPhrase("Source.Empty.Notice");
    }

    public void QAlmanacEntranceClose()
    {
        if (!_qAlmanacOpenFlag) { return; }
        _lAlmanacTurntable.LTurntableEntranceReadiness -= QAlmanacTurnHandle;
        _lAlmanacTurntable.LTurntableEntranceAlteration -= QAlmanacAlterationHandle;
        _qAlmanacPath = string.Empty;
        _qAlmanacPreviewFault = string.Empty;
        _qAlmanacOpenFlag = false;
        _qAlmanacRunner = null;
        QAlmanacChipList.Clear();
        QAlmanacNoticeWording = string.Empty;
    }

    private void QAlmanacTurnHandle() => _qAlmanacRunner?.Invoke(QAlmanacPreviewUpdate);

    private void QAlmanacAlterationHandle(LTurntableAlteration qAlmanacAlteration)
    {
        if (qAlmanacAlteration.LTurntableAlterationSlot != LTurntableSlot.LTurntableSlotStage) { return; }
        _qAlmanacPreviewFault =
            qAlmanacAlteration.LTurntableAlterationResult == LTurntableResult.LTurntableResultFailure
                ? qAlmanacAlteration.LTurntableAlterationMessage : string.Empty;
        _qAlmanacRunner?.Invoke(QAlmanacPreviewUpdate);
    }

    private QAlmanacChip QAlmanacFlagRead()
    {
        LTurntableState qAlmanacState = _lAlmanacTurntable.LTurntableEntranceState;
        bool qAlmanacReadiness = qAlmanacState.LTurntableStateReadiness
            && qAlmanacState.LTurntableStateSource == _qAlmanacPath;
        string qAlmanacLabel = _qAlmanacPhrase(
            qAlmanacReadiness ? "Info.Preview.Available" : "Info.Preview.Unavailable");
        string? qAlmanacTip = qAlmanacReadiness
            ? null
            : string.Format(_qAlmanacPhrase("Info.Error.Preview"),
                string.IsNullOrWhiteSpace(_qAlmanacPreviewFault) ? qAlmanacLabel : _qAlmanacPreviewFault);
        return new(qAlmanacReadiness ? QAlmanacTone.QAlmanacToneReadiness : QAlmanacTone.QAlmanacToneFault,
            qAlmanacLabel, true, qAlmanacTip);
    }

    private void QAlmanacPreviewUpdate()
    {
        if (!_qAlmanacOpenFlag || QAlmanacChipList.Count < 2) { return; }
        QAlmanacChip qAlmanacChip = QAlmanacFlagRead();
        if (QAlmanacChipList.ElementAtOrDefault(1) == qAlmanacChip) { return; }
        QAlmanacChipList.RemoveAt(1);
        QAlmanacChipList.Insert(1, qAlmanacChip);
    }

    internal void QAlmanacEntranceAttach(LEpisodeView? qAlmanacView, LFootageTrackReading? qAlmanacReading)
    {
        if (!_qAlmanacOpenFlag) { return; }
        string qAlmanacPath = qAlmanacView?.LEpisodeFacts.LEpisodePath ?? string.Empty;
        if (!string.Equals(_qAlmanacPath, qAlmanacPath, StringComparison.Ordinal))
        {
            _qAlmanacPreviewFault = string.Empty;
        }
        _qAlmanacPath = qAlmanacPath;
        if (qAlmanacView is null)
        {
            QAlmanacChipList.Clear();
            QAlmanacNoticeWording = _qAlmanacPhrase("Source.Empty.Notice");
            return;
        }

        List<QAlmanacChip> qAlmanacItems = [];
        if (qAlmanacView.LEpisodeVerdict != LEpisodeVerdict.LEpisodeAcceptance)
        {
            string qAlmanacLabel = _qAlmanacPhrase("Info.Facts.Unavailable");
            QAlmanacChipAdd(qAlmanacItems, QAlmanacTone.QAlmanacToneFault, qAlmanacLabel,
                string.Format(_qAlmanacPhrase("Info.Error.FFmpeg"), qAlmanacLabel));
        }
        else
        {
            LEpisodeFacts qAlmanacSource = qAlmanacView.LEpisodeFacts;
            QAlmanacFlagAdd(
                qAlmanacItems,
                qAlmanacSource.LEpisodeFactsPresence,
                "Info.FFmpeg.Processable",
                "Info.FFmpeg.Unprocessable",
                "Info.Error.FFmpeg");
            qAlmanacItems.Add(QAlmanacFlagRead());
            if (qAlmanacView.LEpisodeReachPresence)
            {
                QAlmanacChipAdd(
                    qAlmanacItems,
                    QAlmanacTone.QAlmanacToneBody,
                    QAlmanacDurationFormat(qAlmanacView.LEpisodeReach.LHourglassSpan));
            }

            if (qAlmanacSource.LEpisodeFactsPresence)
            {
                if (qAlmanacSource.LEpisodeVideoPresence == LEpisodePresence.LEpisodePresenceExistence)
                {
                    if (qAlmanacSource.LEpisodeSizeKind == LEpisodeSizeKind.LEpisodeSizeDimensions)
                    {
                        QAlmanacChipAdd(
                            qAlmanacItems,
                            QAlmanacTone.QAlmanacToneBody,
                            string.Create(
                                CultureInfo.InvariantCulture,
                                $"{qAlmanacSource.LEpisodeWidth}×{qAlmanacSource.LEpisodeHeight}"));
                    }

                    if (qAlmanacSource.LEpisodeRatePresence && qAlmanacSource.LEpisodeRateDenominator > 0)
                    {
                        double qAlmanacRate = (double)qAlmanacSource.LEpisodeRateNumerator
                            / qAlmanacSource.LEpisodeRateDenominator;
                        if (qAlmanacRate > 0d)
                        {
                            QAlmanacChipAdd(
                                qAlmanacItems,
                                QAlmanacTone.QAlmanacToneBody,
                                string.Create(CultureInfo.InvariantCulture, $"{qAlmanacRate:0.##} fps"));
                        }
                    }

                    if (qAlmanacSource.LEpisodeCodingPresence)
                    {
                        string qAlmanacCoding = QAlmanacCodecFormat(qAlmanacSource.LEpisodeCoding);
                        if (qAlmanacCoding.Length > 0)
                        {
                            QAlmanacChipAdd(qAlmanacItems, QAlmanacTone.QAlmanacToneBody, qAlmanacCoding);
                        }
                    }
                }
                else
                {
                    QAlmanacChipAdd(
                        qAlmanacItems,
                        QAlmanacTone.QAlmanacToneBody,
                        _qAlmanacPhrase("Info.Audio.Only"));
                }

                if (qAlmanacSource.LEpisodeAudioPresence == LEpisodePresence.LEpisodePresenceExistence)
                {
                    string qAlmanacAudio = QAlmanacAudioRead(qAlmanacReading);
                    if (qAlmanacAudio.Length > 0)
                    {
                        QAlmanacChipAdd(qAlmanacItems, QAlmanacTone.QAlmanacToneBody, qAlmanacAudio);
                    }

                    if (qAlmanacSource.LEpisodeSampleratePresence && qAlmanacSource.LEpisodeSamplerate > 0)
                    {
                        string qAlmanacKilohertz = (qAlmanacSource.LEpisodeSamplerate / 1000.0)
                            .ToString("0.#", CultureInfo.InvariantCulture);
                        QAlmanacChipAdd(qAlmanacItems, QAlmanacTone.QAlmanacToneBody, $"{qAlmanacKilohertz} kHz");
                    }

                    if (qAlmanacSource.LEpisodeChannelPresence && qAlmanacSource.LEpisodeChannel > 0)
                    {
                        QAlmanacChipAdd(
                            qAlmanacItems,
                            QAlmanacTone.QAlmanacToneBody,
                            QAlmanacChannelFormat(qAlmanacSource.LEpisodeChannel));
                    }
                }
                else
                {
                    QAlmanacChipAdd(
                        qAlmanacItems,
                        QAlmanacTone.QAlmanacToneBody,
                        _qAlmanacPhrase("Info.Audio.None"));
                }
            }
        }

        QAlmanacNoticeWording = string.Empty;
        QAlmanacChipSync(qAlmanacItems);
    }

    private void QAlmanacFlagAdd(
        List<QAlmanacChip> qAlmanacItems,
        bool qAlmanacState,
        string qAlmanacReadyKey,
        string qAlmanacFaultKey,
        string qAlmanacTipKey)
    {
        string qAlmanacLabel = _qAlmanacPhrase(qAlmanacState ? qAlmanacReadyKey : qAlmanacFaultKey);
        QAlmanacChipAdd(
            qAlmanacItems,
            qAlmanacState ? QAlmanacTone.QAlmanacToneReadiness : QAlmanacTone.QAlmanacToneFault,
            qAlmanacLabel,
            qAlmanacState ? null : string.Format(_qAlmanacPhrase(qAlmanacTipKey), qAlmanacLabel));
    }

    private static void QAlmanacChipAdd(
        List<QAlmanacChip> qAlmanacItems,
        QAlmanacTone qAlmanacTone,
        string qAlmanacCaption,
        string? qAlmanacTip = null) =>
        qAlmanacItems.Add(new QAlmanacChip(qAlmanacTone, qAlmanacCaption, qAlmanacItems.Count > 0, qAlmanacTip));

    private void QAlmanacChipSync(List<QAlmanacChip> qAlmanacItems)
    {
        if (QAlmanacChipList.SequenceEqual(qAlmanacItems)) { return; }
        QAlmanacChipList.Clear();
        foreach (QAlmanacChip qAlmanacItem in qAlmanacItems) { QAlmanacChipList.Add(qAlmanacItem); }
    }

    private string QAlmanacDurationFormat(TimeSpan qAlmanacSpan) =>
        _lAlmanacNumeral.LNumeralStopwatchFormat(
            TimeSpan.FromSeconds(Math.Max(0L, (long)qAlmanacSpan.TotalSeconds)), false);

    private static string QAlmanacAudioRead(LFootageTrackReading? qAlmanacReading)
    {
        if (qAlmanacReading?.LFootageVerdict != LFootageVerdict.LFootageAcceptance) { return string.Empty; }
        foreach (LFootageTrack qAlmanacTrack in qAlmanacReading.LFootageTrackList)
        {
            if (qAlmanacTrack.LFootageTrackStream == LFootageStream.LFootageStreamAudio
                && qAlmanacTrack.LFootageCodingPresence)
            {
                return QAlmanacCodecFormat(qAlmanacTrack.LFootageCoding);
            }
        }

        return string.Empty;
    }

    private string QAlmanacChannelFormat(uint qAlmanacChannel) => qAlmanacChannel switch
    {
        1 => _qAlmanacPhrase("Encoder.Value.Mono"),
        2 => _qAlmanacPhrase("Encoder.Value.Stereo"),
        _ => string.Create(CultureInfo.InvariantCulture, $"{qAlmanacChannel}ch"),
    };

    private static string QAlmanacCodecFormat(string qAlmanacCoding)
    {
        if (string.IsNullOrWhiteSpace(qAlmanacCoding)) { return string.Empty; }
        return qAlmanacCoding.Trim().ToLowerInvariant() switch
        {
            "h264" or "avc" => "H.264",
            "hevc" or "h265" => "H.265",
            "aac" => "AAC",
            "mp3" => "MP3",
            "flac" => "FLAC",
            "pcm_s16le" => "PCM",
            _ => qAlmanacCoding.Trim().ToUpperInvariant(),
        };
    }
}

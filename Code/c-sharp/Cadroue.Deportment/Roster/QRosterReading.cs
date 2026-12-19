using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QRosterReading
{
    internal static string QRosterSizeFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountSizeState switch
        {
            LHeadcountState.LHeadcountFactValue => QRosterByteFormat(qRosterSide.LHeadcountSize, qRosterPhrase),
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => qRosterPhrase("Roster.Value.Unknown"),
        };

    internal static string QRosterScaleFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountScaleState switch
        {
            LHeadcountState.LHeadcountFactMedia =>
                $"{qRosterSide.LHeadcountWidth} x {qRosterSide.LHeadcountHeight}",
            LHeadcountState.LHeadcountFactSetting =>
                string.IsNullOrWhiteSpace(qRosterSide.LHeadcountScale)
                    ? qRosterPhrase("Roster.Value.Unknown")
                    : qRosterSide.LHeadcountScale.Replace("x", " x ").Replace("X", " x ").Replace("×", " x "),
            LHeadcountState.LHeadcountFactSound => qRosterPhrase("Roster.AudioOnly"),
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => qRosterPhrase("Roster.Value.Unknown"),
        };

    internal static string QRosterRateFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountRateState switch
        {
            LHeadcountState.LHeadcountFactMedia => $"{qRosterSide.LHeadcountFrequency:0.###} fps",
            LHeadcountState.LHeadcountFactSetting =>
                string.IsNullOrWhiteSpace(qRosterSide.LHeadcountRate)
                    ? qRosterPhrase("Roster.Value.Unknown")
                    : $"{qRosterSide.LHeadcountRate} fps",
            LHeadcountState.LHeadcountFactSound => qRosterPhrase("Roster.AudioOnly"),
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => qRosterPhrase("Roster.Value.Unknown"),
        };

    internal static string QRosterIntervalFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountIntervalState switch
        {
            LHeadcountState.LHeadcountFactValue when qRosterSide.LHeadcountKeyframe > 0 =>
                string.Format(qRosterPhrase("Roster.Field.KeyframeRate"), qRosterSide.LHeadcountKeyframe),
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => qRosterPhrase("Roster.Value.Unknown"),
        };

    internal static string QRosterDurationFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountDurationState switch
        {
            LHeadcountState.LHeadcountFactValue =>
                QRosterSpanFormat(TimeSpan.FromMilliseconds(qRosterSide.LHeadcountDuration)),
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => qRosterPhrase("Roster.Value.Unknown"),
        };

    internal static string QRosterExtensionFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountExtension.LHeadcountPresence != 0
        && !string.IsNullOrWhiteSpace(qRosterSide.LHeadcountExtension.LHeadcountValue)
            ? qRosterSide.LHeadcountExtension.LHeadcountValue.ToUpperInvariant()
            : qRosterPhrase("Roster.Value.Unknown");

    internal static bool QRosterSoundCheck(LHeadcountSide qRosterSide) =>
        qRosterSide.LHeadcountSamplerate.LHeadcountPresence != 0
        && qRosterSide.LHeadcountSamplerate.LHeadcountValue > 0;

    internal static string QRosterCodingFormat(LHeadcountSide qRosterSide) =>
        qRosterSide.LHeadcountCoding.LHeadcountPresence != 0
        && !string.IsNullOrWhiteSpace(qRosterSide.LHeadcountCoding.LHeadcountValue)
            ? qRosterSide.LHeadcountCoding.LHeadcountValue.ToUpperInvariant()
            : "-";

    internal static string QRosterBitrateFormat(LHeadcountSide qRosterSide) =>
        qRosterSide.LHeadcountBitrate.LHeadcountPresence != 0 && qRosterSide.LHeadcountBitrate.LHeadcountValue > 0
            ? $"{Math.Round(qRosterSide.LHeadcountBitrate.LHeadcountValue / 1000d)}k"
            : "-";

    internal static string QRosterSamplerateFormat(LHeadcountSide qRosterSide) =>
        qRosterSide.LHeadcountSamplerate.LHeadcountPresence != 0 && qRosterSide.LHeadcountSamplerate.LHeadcountValue > 0
            ? $"{qRosterSide.LHeadcountSamplerate.LHeadcountValue} Hz"
            : "-";

    internal static string QRosterLoudnessFormat(LHeadcountSide qRosterSide, Func<string, string> qRosterPhrase) =>
        qRosterSide.LHeadcountLoudnessState switch
        {
            LHeadcountState.LHeadcountFactValue => $"{qRosterSide.LHeadcountLoudness:0.#} LUFS",
            LHeadcountState.LHeadcountFactMeasurement => qRosterPhrase("Roster.Value.Measuring"),
            _ => "-",
        };

    internal static string QRosterStampFormat(
        LHeadcountOption<long> qRosterMoment, Func<string, string> qRosterPhrase) =>
        qRosterMoment.LHeadcountPresence != 0
            ? new DateTime(qRosterMoment.LHeadcountValue).ToString("yyyy-MM-dd HH:mm:ss")
            : qRosterPhrase("Roster.Value.NotYet");

    internal static string QRosterPhaseFormat(
        LHeadcountCondition qRosterCondition, LHeadcountPhase qRosterPhase, Func<string, string> qRosterPhrase) =>
        qRosterPhrase(qRosterCondition switch
        {
            LHeadcountCondition.LHeadcountConditionCompletion => "Roster.State.Done",
            LHeadcountCondition.LHeadcountConditionFailure => "Roster.State.Failed",
            LHeadcountCondition.LHeadcountUnresolvedCondition => "Roster.State.Unresolved",
            LHeadcountCondition.LHeadcountPartialCondition => "Roster.State.Partial",
            LHeadcountCondition.LHeadcountConditionBlockage => "Roster.State.Blocked",
            LHeadcountCondition.LHeadcountConditionCancellation => "Roster.State.Cancelled",
            _ => qRosterPhase switch
            {
                LHeadcountPhase.LHeadcountPhaseEncoding => "Roster.Phase.Processing",
                LHeadcountPhase.LHeadcountPhaseStartup => "Roster.Phase.Started",
                _ => "Roster.Phase.NotStarted",
            },
        });

    internal static string QRosterByteFormat(long qRosterSize, Func<string, string> qRosterPhrase)
    {
        if (qRosterSize < 0) { return qRosterPhrase("Roster.Value.Unknown"); }
        double qRosterValue = qRosterSize / 1048576d;
        return qRosterValue >= 1024d
            ? $"{qRosterValue / 1024d:0.#} GiB"
            : $"{Math.Round(qRosterValue)} MiB";
    }

    internal static string QRosterSpanFormat(TimeSpan qRosterSpan)
    {
        if (qRosterSpan < TimeSpan.Zero) { qRosterSpan = TimeSpan.Zero; }
        int qRosterCount = (int)qRosterSpan.TotalHours;
        return qRosterCount > 0
            ? $"{qRosterCount}:{qRosterSpan.Minutes:00}:{qRosterSpan.Seconds:00}"
            : $"{qRosterSpan.Minutes}:{qRosterSpan.Seconds:00}";
    }

    internal static string QRosterCountFormat(int qRosterCount, Func<string, string> qRosterPhrase) =>
        qRosterCount == 1
            ? qRosterPhrase("Roster.Summary.FileOne")
            : string.Format(qRosterPhrase("Roster.Summary.FileMany"), qRosterCount);
}

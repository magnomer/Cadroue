using System.Globalization;

namespace Cadroue.Capsule;

internal static class LNumeralMedia
{
    private const double LNumeralCurveSize = 150.0;
    private const double LNumeralHistogramHeadroom = 0.94;

    internal static string LNumeralPercentFormat(double lNumeralValue) =>
        (lNumeralValue * 100.0).ToString("0.#", CultureInfo.InvariantCulture);

    internal static (double, double)[] LNumeralHistogramBuild(ReadOnlySpan<uint> lNumeralHistogram)
    {
        if (lNumeralHistogram.Length < 2)
            return [];
        uint lNumeralPeak = 0;
        foreach (uint lNumeralBin in lNumeralHistogram)
            if (lNumeralBin > lNumeralPeak)
                lNumeralPeak = lNumeralBin;
        if (lNumeralPeak == 0)
            return [];
        List<(double, double)> lNumeralArea = new(lNumeralHistogram.Length + 2) { (0, LNumeralCurveSize) };
        double lNumeralSpan = lNumeralHistogram.Length - 1;
        double lNumeralHeight = LNumeralCurveSize * LNumeralHistogramHeadroom / (double)lNumeralPeak;
        int lNumeralIndex = 0;
        foreach (uint lNumeralBin in lNumeralHistogram)
        {
            double lNumeralAbscissa = lNumeralIndex / (double)lNumeralSpan * LNumeralCurveSize;
            double lNumeralOrdinate = LNumeralCurveSize - (lNumeralBin * lNumeralHeight);
            lNumeralArea.Add((lNumeralAbscissa, lNumeralOrdinate));
            lNumeralIndex++;
        }
        lNumeralArea.Add((LNumeralCurveSize, LNumeralCurveSize));
        return [.. lNumeralArea];
    }

    internal static double LNumeralFractionResolve(IEnumerable<double> lNumeralSequence) =>
        lNumeralSequence
            .Select(lNumeralValue => double.IsFinite(lNumeralValue) ? Math.Clamp(lNumeralValue, 0, 1) : 0)
            .DefaultIfEmpty()
            .Average();

    internal static string LNumeralMediaFormat(LNumeralQuantity lNumeralQuantity, CultureInfo lNumeralCulture) =>
        lNumeralQuantity switch
        {
            LNumeralSpan lNumeralSpan => LNumeralDialFormat(lNumeralSpan, lNumeralCulture),
            _ => string.Empty,
        };

    internal static string LNumeralStopwatchFormat(
        TimeSpan lNumeralSpan, bool lNumeralRemainder, CultureInfo lNumeralCulture)
    {
        long lNumeralSeconds = Math.DivRem(lNumeralSpan.Ticks, TimeSpan.TicksPerSecond, out long lNumeralTicks);
        if (lNumeralRemainder || lNumeralTicks != 0) { lNumeralSeconds++; }
        long lNumeralHours = lNumeralSeconds / 3600;
        return lNumeralHours > 0
            ? string.Create(lNumeralCulture,
                $"{lNumeralHours}:{lNumeralSeconds / 60 % 60:00}:{lNumeralSeconds % 60:00}")
            : string.Create(lNumeralCulture, $"{lNumeralSeconds / 60:00}:{lNumeralSeconds % 60:00}");
    }

    private static string LNumeralDialFormat(LNumeralSpan lNumeralSpan, CultureInfo lNumeralCulture)
    {
        TimeSpan lNumeralValue = lNumeralSpan.LNumeralSpanValue;
        int lNumeralHours = lNumeralValue.Days * 24 + lNumeralValue.Hours;
        return lNumeralHours > 0
            ? string.Create(lNumeralCulture, $"{lNumeralHours}:{lNumeralValue.Minutes:00}:{lNumeralValue.Seconds:00}")
            : string.Create(lNumeralCulture, $"{lNumeralValue.Minutes}:{lNumeralValue.Seconds:00}");
    }
}

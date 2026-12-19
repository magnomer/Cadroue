using System.Globalization;

namespace Cadroue.Capsule;

public sealed class LNumeralEntrance
{
    private readonly CultureInfo _lNumeralEntranceCulture = CultureInfo.InvariantCulture;

    private LNumeralEntrance()
    {
    }

    public static LNumeralEntrance LNumeralEntranceCreate() => new();

    public static string LNumeralPercentFormat(double lNumeralValue) =>
        LNumeralMedia.LNumeralPercentFormat(lNumeralValue);

    public static (double, double)[] LNumeralHistogramBuild(ReadOnlySpan<uint> lNumeralHistogram) =>
        LNumeralMedia.LNumeralHistogramBuild(lNumeralHistogram);

    public static double LNumeralFractionResolve(IEnumerable<double> lNumeralSequence) =>
        LNumeralMedia.LNumeralFractionResolve(lNumeralSequence);

    public string LNumeralStopwatchFormat(TimeSpan lNumeralSpan, bool lNumeralRemainder) =>
        LNumeralMedia.LNumeralStopwatchFormat(lNumeralSpan, lNumeralRemainder, _lNumeralEntranceCulture);

    public string LNumeralEntranceFormat(LNumeralQuantity lNumeralQuantity) =>
        LNumeralMedia.LNumeralMediaFormat(lNumeralQuantity, _lNumeralEntranceCulture);
}

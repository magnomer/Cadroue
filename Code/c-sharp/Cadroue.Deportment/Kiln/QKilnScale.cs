using System.Globalization;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnScale
{
    internal const double QKilnDimensionLimit = 7680;
    internal const double QKilnQualityLimit = 51;
    internal const double QKilnBitrateLimit = 320;

    private static readonly (string Width, string Height, string Label)[] QKilnTiers =
    [
        (string.Empty, string.Empty, string.Empty),
        ("640", "360", "360p"),
        ("1280", "720", "720p"),
        ("1920", "1080", "1080p"),
        ("2560", "1440", "1440p"),
        ("3840", "2160", "2160p"),
    ];

    private static readonly int[] QKilnSampleRates =
        [8000, 11025, 16000, 22050, 24000, 32000, 44100, 48000, 88200, 96000, 176400, 192000];

    private static readonly string[] QKilnChannelLayouts =
        ["mono", "stereo", "2.1", "3.0", "4.0", "5.0", "5.1", "6.1", "7.1"];

    private static readonly (string Key, string Label)[] QKilnSpeedPresets =
    [
        ("veryslow", "Very slow"),
        ("slower", "Slower"),
        ("slow", "Slow"),
        ("medium", "Medium"),
        ("fast", "Fast"),
        ("faster", "Faster"),
        ("veryfast", "Very fast"),
        ("superfast", "Super fast"),
        ("ultrafast", "Ultra fast"),
    ];

    internal static (string Width, string Height) QKilnTierRead(int lKilnTier)
    {
        (string Width, string Height, string Label) lKilnEntry = QKilnTiers.ElementAtOrDefault(lKilnTier);
        return (lKilnEntry.Width ?? string.Empty, lKilnEntry.Height ?? string.Empty);
    }

    internal static string QKilnTierFormat(int lKilnTier, Func<string, string> lKilnWord) => lKilnTier switch
    {
        0 => lKilnWord("Encoder.Sample.Source"),
        >= 1 and <= 5 => QKilnTiers.ElementAtOrDefault(lKilnTier).Label ?? lKilnWord("Encoder.Value.Custom"),
        _ => lKilnWord("Encoder.Value.Custom"),
    };

    internal static string QKilnSpeedFormat(int lKilnIndex) =>
        QKilnSpeedPresets.ElementAtOrDefault(Math.Clamp(lKilnIndex, 0, QKilnSpeedPresets.Length - 1)).Label
        ?? "Ultra fast";

    internal static int QKilnSpeedFind(string lKilnSpeed)
    {
        string lKilnEntry = lKilnSpeed.Trim();
        int lKilnIndex = Array.FindIndex(
            QKilnSpeedPresets,
            lKilnItem => string.Equals(lKilnItem.Key, lKilnEntry, StringComparison.OrdinalIgnoreCase));
        return lKilnIndex >= 0 ? lKilnIndex : 3;
    }

    internal static int QKilnSampleFind(string lKilnSample)
    {
        if (!int.TryParse(lKilnSample.Trim(), CultureInfo.InvariantCulture, out int lKilnRate) || lKilnRate <= 0)
        { return 0; }

        int lKilnTarget = 1;
        int lKilnGap = int.MaxValue;
        int lKilnIndex = 1;
        foreach (int lKilnItem in QKilnSampleRates)
        {
            int lKilnDelta = Math.Abs(lKilnItem - lKilnRate);
            if (lKilnDelta < lKilnGap) { (lKilnGap, lKilnTarget) = (lKilnDelta, lKilnIndex); }
            lKilnIndex++;
        }

        return lKilnTarget;
    }

    internal static string QKilnChannelRead(int lKilnIndex) =>
        QKilnChannelLayouts.ElementAtOrDefault(lKilnIndex - 1) ?? string.Empty;

    internal static int QKilnChannelFind(string lKilnChannel)
    {
        string lKilnEntry = lKilnChannel.Trim();
        int lKilnIndex = Array.FindIndex(
            QKilnChannelLayouts, lKilnItem => string.Equals(lKilnItem, lKilnEntry, StringComparison.OrdinalIgnoreCase));
        return lKilnIndex >= 0 ? lKilnIndex + 1 : 0;
    }

    internal static double QKilnQualityRead(string lKilnValue, double lKilnMaximum)
    {
        string lKilnEntry = lKilnValue.Trim().TrimEnd('k', 'K', 'm', 'M');
        return double.TryParse(lKilnEntry, CultureInfo.InvariantCulture, out double lKilnNumber)
            && double.IsFinite(lKilnNumber)
            ? Math.Clamp(lKilnNumber, 0, lKilnMaximum)
            : 0;
    }

    internal static double QKilnDimensionRead(string lKilnValue) =>
        int.TryParse(lKilnValue.Trim(), CultureInfo.InvariantCulture, out int lKilnNumber) && lKilnNumber > 0
            ? Math.Clamp(lKilnNumber, 0, QKilnDimensionLimit)
            : 0;

    internal static string QKilnSlotFormat(byte lKilnSlot, double lKilnValue)
    {
        int lKilnNumber = (int)Math.Round(lKilnValue);
        return lKilnSlot switch
        {
            11 => lKilnNumber.ToString(CultureInfo.InvariantCulture),
            12 => QKilnSpeedPresets.ElementAtOrDefault(Math.Clamp(lKilnNumber, 0, QKilnSpeedPresets.Length - 1)).Key
                ?? "ultrafast",
            13 or 14 => lKilnNumber == 0 ? string.Empty : lKilnNumber.ToString(CultureInfo.InvariantCulture),
            15 => lKilnValue == 0 ? string.Empty : lKilnValue.ToString(CultureInfo.InvariantCulture),
            21 => lKilnNumber == 0 ? string.Empty : lKilnNumber.ToString(CultureInfo.InvariantCulture) + "k",
            23 => QKilnSampleRates.ElementAtOrDefault(lKilnNumber - 1) is int lKilnRate && lKilnRate > 0
                ? lKilnRate.ToString(CultureInfo.InvariantCulture)
                : string.Empty,
            24 => QKilnChannelRead(lKilnNumber),
            _ => string.Empty,
        };
    }

    internal static double QKilnFramerateRead(string lKilnFramerate)
    {
        int lKilnSeparator = lKilnFramerate.IndexOf('/');
        if (lKilnSeparator > 0
            && ulong.TryParse(lKilnFramerate.AsSpan(0, lKilnSeparator), out ulong lKilnNumerator)
            && ulong.TryParse(lKilnFramerate.AsSpan(lKilnSeparator + 1), out ulong lKilnDenominator)
            && lKilnDenominator > 0)
        {
            return (double)lKilnNumerator / lKilnDenominator;
        }

        return double.TryParse(lKilnFramerate, CultureInfo.InvariantCulture, out double lKilnNumber)
            && double.IsFinite(lKilnNumber)
            ? lKilnNumber
            : 0;
    }
}

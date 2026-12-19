using System.Globalization;
using System.IO;
using System.Text;
using FlyleafLib;
using FlyleafLib.MediaFramework.MediaRenderer;

namespace Cadroue.Capsule;

internal static class LPlatterTable
{
    private const char LPlatterQuotation = '"';
    internal const string LPlatterHomeFolder = "local-flyleaf";
    internal const string LPlatterFallbackFolder = "flyleaf";
    internal const string LPlatterLibraryFile = "FlyleafLib.dll";
    internal const string LPlatterCodecPattern = "avcodec-*.dll";
    internal const string LPlatterAssemblySuffix = ".dll";
    internal const string LPlatterDebugLevel = "Debug";
    internal const string LPlatterQuietLevel = "Quiet";
    internal const string LPlatterJournalPattern = "flyleaf-debug-{0}.log";
    internal const string LPlatterCompletionLabel = "Ended";
    internal const int LPlatterUpdateInterval = 250;
    internal const int LPlatterPercentLimit = 100;
    internal const int LPlatterAngleLimit = 180;
    internal const float LPlatterLightLimit = 0.5f;
    internal const float LPlatterGainLimit = 2f;
    internal const float LPlatterRadianLimit = 3.14f;

    internal static IReadOnlyList<string> LPlatterTableSplit(string? lPlatterRoute, char lPlatterSeparator)
    {
        if (string.IsNullOrEmpty(lPlatterRoute))
        {
            return [];
        }

        List<string> lPlatterEntries = [];
        StringBuilder lPlatterBuffer = new();
        bool lPlatterQuotationFlag = false;
        foreach (char lPlatterLetter in lPlatterRoute)
        {
            lPlatterQuotationFlag ^= lPlatterLetter == LPlatterQuotation;
            if (!lPlatterQuotationFlag && lPlatterLetter == lPlatterSeparator)
            {
                lPlatterEntries.Add(lPlatterBuffer.ToString().Trim(LPlatterQuotation));
                _ = lPlatterBuffer.Clear();
            }
            else
            {
                _ = lPlatterBuffer.Append(lPlatterLetter);
            }
        }

        lPlatterEntries.Add(lPlatterBuffer.ToString().Trim(LPlatterQuotation));
        return lPlatterEntries;
    }

    internal static (string, string) LPlatterTableFormat(LTurntableTrace lPlatterDetail, int lPlatterProcess)
    {
        bool lPlatterVerbosity = lPlatterDetail == LTurntableTrace.LTurntableTraceVerbosity;
        string lPlatterLevel = lPlatterVerbosity ? LPlatterDebugLevel : LPlatterQuietLevel;
        string lPlatterJournal = lPlatterVerbosity
            ? string.Format(CultureInfo.InvariantCulture, LPlatterJournalPattern, lPlatterProcess)
            : string.Empty;
        return (lPlatterLevel, lPlatterJournal);
    }

    internal static LTurntableSpark LPlatterTableSelect(Exception lPlatterFault) =>
        lPlatterFault is DllNotFoundException or EntryPointNotFoundException
            or BadImageFormatException or FileNotFoundException or FileLoadException
            ? LTurntableSpark.LTurntableSparkUnavailability
            : LTurntableSpark.LTurntableSparkFailure;

    internal static int LPlatterTableClamp(TimeSpan lPlatterCursor) =>
        Math.Max(0, int.CreateSaturating(lPlatterCursor.TotalMilliseconds));

    internal static int LPlatterTableClamp(double lPlatterVolume) =>
        Math.Clamp(int.CreateSaturating(Math.Round(lPlatterVolume)), 0, LPlatterPercentLimit);

    internal static LTurntableReading LPlatterTableBuild(long lPlatterTicks, string lPlatterStatus) =>
        new(TimeSpan.FromTicks(Math.Max(0, lPlatterTicks)),
            string.Equals(lPlatterStatus, LPlatterCompletionLabel, StringComparison.Ordinal));

    internal static void LPlatterTablePrepare(Config.VideoConfig lPlatterVideo)
    {
        LPlatterTableAdd(
            lPlatterVideo, FLFilters.Brightness, LPlatterPercentLimit, -LPlatterLightLimit, LPlatterLightLimit);
        LPlatterTableAdd(lPlatterVideo, FLFilters.Contrast, LPlatterPercentLimit, 0f, LPlatterGainLimit);
        LPlatterTableAdd(lPlatterVideo, FLFilters.Saturation, LPlatterPercentLimit, 0f, LPlatterGainLimit);
        LPlatterTableAdd(lPlatterVideo, FLFilters.Hue, LPlatterAngleLimit, -LPlatterRadianLimit, LPlatterRadianLimit);
    }

    internal static void LPlatterTableSet(Config.VideoConfig lPlatterVideo, FLFilters lPlatterKind, int lPlatterValue)
    {
        if (lPlatterVideo.FLFilters.TryGetValue(lPlatterKind, out FLFilter? lPlatterItem))
        { lPlatterItem.Value = lPlatterValue; }
    }

    private static void LPlatterTableAdd(Config.VideoConfig lPlatterVideo, FLFilters lPlatterKind,
        int lPlatterLimit, float lPlatterOrigin, float lPlatterCeiling)
    {
        FLFilter lPlatterItem = new() { Filter = lPlatterKind, Minimum = -lPlatterLimit, Maximum = lPlatterLimit };
        (lPlatterItem.Default, lPlatterItem.Value, lPlatterItem.Step) = (0, 0, 1);
        (lPlatterItem.MinimumPS, lPlatterItem.MaximumPS) = (lPlatterOrigin, lPlatterCeiling);
        _ = lPlatterVideo.FLFilters.TryAdd(lPlatterKind, lPlatterItem);
    }
}

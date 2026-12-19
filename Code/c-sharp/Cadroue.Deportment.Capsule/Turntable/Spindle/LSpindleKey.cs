using System.Globalization;
using System.IO;
using System.Text;

namespace Cadroue.Capsule;

internal static class LSpindleKey
{
    private const char LSpindleQuotation = '"';
    internal const string LSpindleLibraryFile = "libmpv-2.dll";
    internal const double LSpindleVolumeScale = 100d, LSpindleVolumeFactor = 0.01d;
    internal const int LSpindleChildStyle = 0x50000000, LSpindleMessageParent = -3, LSpindleMonitorFlag = 2;
    internal const int LSpindleMonitorBytes = 104, LSpindleMonitorOffset = 40;
    internal const int LSpindleDeviceBytes = 840, LSpindleDeviceOffset = 4, LSpindleAdapterOffset = 68;
    private static readonly (string, string)[] LSpindleDefaultOptions =
    [
        ("sub-auto", "no"), ("input-default-bindings", "no"), ("input-vo-keyboard", "no"),
        ("osc", "no"), ("keep-open", "yes"), ("pause", "yes"), ("vd-lavc-threads", "4"),
    ];

    internal static (string, string)[] LSpindleKeyBuild(string lSpindleColor, IntPtr lWindow, string lSpindleAdapter) =>
    [
        .. LSpindleDefaultOptions, ("background-color", lSpindleColor),
        ("wid", lWindow.ToInt64().ToString(CultureInfo.InvariantCulture)),
        .. lSpindleAdapter.Length == 0 ? [] : new[] { ("d3d11-adapter", lSpindleAdapter) },
    ];

    internal static string LSpindleKeyFormat(double lSpindleLevel)
    {
        double lSpindleVolume = Math.Clamp(lSpindleLevel, 0d, LSpindleVolumeScale);
        double lSpindleCurve = LSpindleVolumeScale * Math.Cbrt(lSpindleVolume * LSpindleVolumeFactor);
        return lSpindleCurve.ToString(CultureInfo.InvariantCulture);
    }

    internal static string LSpindleKeyFormat(string lSpindleChain) =>
        lSpindleChain.Length == 0 ? string.Empty
            : string.Format(CultureInfo.InvariantCulture, "lavfi=[{0}]", lSpindleChain);

    internal static string?[] LSpindleKeyBuild(TimeSpan lSpindleCursor, LTurntablePosition lSpindlePosition) =>
        [
            "seek", lSpindleCursor.TotalSeconds.ToString(CultureInfo.InvariantCulture),
            lSpindlePosition == LTurntablePosition.LTurntablePositionPrecision
                ? "absolute+exact" : "absolute+keyframes", null,
        ];

    internal static LTurntableReading LSpindleKeyRead(LAccordAnswer lSpindleTime, LAccordAnswer lSpindleEnd) =>
        new(LSpindleKeyConvert(lSpindleTime) ?? TimeSpan.Zero,
            lSpindleEnd is { LAccordAnswerPresence: true, LAccordAnswerResult: >= 0, LAccordAnswerNumber: not 0 });

    internal static LSpindleSlot LSpindleKeyAdd(
        Dictionary<LTurntableSlot, LSpindleSlot> lSpindleSlots, LTurntableSlot lSpindleSlot)
    {
        if (!lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry))
        { lSpindleEntry = new LSpindleSlot(); lSpindleSlots.Add(lSpindleSlot, lSpindleEntry); }
        return lSpindleEntry;
    }

    internal static IReadOnlyList<string> LSpindleKeySplit(
        string lSpindleFolder, string lSpindleBase, string? lSpindleRoute, char lSpindleSeparator)
    {
        List<string> lSpindleEntries = [];
        if (!string.IsNullOrWhiteSpace(lSpindleFolder)) { lSpindleEntries.Add(lSpindleFolder); }
        if (!string.IsNullOrWhiteSpace(lSpindleBase)) { lSpindleEntries.Add(lSpindleBase); }
        if (string.IsNullOrEmpty(lSpindleRoute)) { return lSpindleEntries; }
        StringBuilder lSpindleBuffer = new();
        bool lSpindleQuotationFlag = false;
        foreach (char lSpindleLetter in lSpindleRoute)
        {
            lSpindleQuotationFlag ^= lSpindleLetter == LSpindleQuotation;
            if (!lSpindleQuotationFlag && lSpindleLetter == lSpindleSeparator)
            {
                string lSpindleEntry = lSpindleBuffer.ToString().Trim().Trim(LSpindleQuotation);
                if (Path.IsPathRooted(lSpindleEntry)) { lSpindleEntries.Add(lSpindleEntry); }
                _ = lSpindleBuffer.Clear();
            }
            else { _ = lSpindleBuffer.Append(lSpindleLetter); }
        }
        string lSpindleTail = lSpindleBuffer.ToString().Trim().Trim(LSpindleQuotation);
        if (Path.IsPathRooted(lSpindleTail)) { lSpindleEntries.Add(lSpindleTail); }
        return lSpindleEntries;
    }

    internal static TimeSpan? LSpindleKeyConvert(LAccordAnswer lSpindleAnswer)
    {
        if (!lSpindleAnswer.LAccordAnswerPresence || lSpindleAnswer.LAccordAnswerResult < 0
            || !double.IsFinite(lSpindleAnswer.LAccordAnswerNumber) || lSpindleAnswer.LAccordAnswerNumber < 0)
        { return null; }
        try { return TimeSpan.FromSeconds(lSpindleAnswer.LAccordAnswerNumber); }
        catch (OverflowException) { return null; }
    }

    internal static void LSpindleKeyRecord<Key, Item>(
        Dictionary<Key, Item> lSpindleTable, Key lSpindleKey, Item lSpindleItem) where Key : notnull
    { _ = lSpindleTable.Remove(lSpindleKey); lSpindleTable.Add(lSpindleKey, lSpindleItem); }
}

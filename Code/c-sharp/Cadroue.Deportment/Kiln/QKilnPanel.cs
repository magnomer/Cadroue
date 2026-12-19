using System.Collections.ObjectModel;
using System.Globalization;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnPanel
{
    private const string QKilnCoderSeparator = " / ";

    private static readonly string[] QKilnPictureEncoders =
    [
        "H.264, x264 / libx264",
        "H.265, x265 / libx265",
        "VP9 / libvpx-vp9",
        "AV1, AOM / libaom-av1",
    ];

    private static readonly string[] QKilnSoundEncoders =
    [
        "AAC / aac",
        "Opus / libopus",
        "MP3 / libmp3lame",
        "FLAC / flac",
    ];

    private static readonly (string Key, string Resource)[] QKilnPixelFormats =
    [
        ("Auto", "Encoder.Codec.Auto"),
        ("yuv420p", "Encoder.Pixel.Yuv420"),
        ("yuv422p", "Encoder.Pixel.Yuv422"),
        ("yuv444p", "Encoder.Pixel.Yuv444"),
        ("yuv420p10le", "Encoder.Pixel.Yuv420Ten"),
        ("yuv422p10le", "Encoder.Pixel.Yuv422Ten"),
        ("yuv444p10le", "Encoder.Pixel.Yuv444Ten"),
    ];

    internal static QKilnCaption QKilnCaptionBuild(Func<string, string> lKilnWord) => new(
        lKilnWord("Encoder.Window.Title"),
        lKilnWord("Encoder.Button.OK"),
        lKilnWord("Encoder.Button.Cancel"),
        lKilnWord("Encoder.Sheet.Output"),
        lKilnWord("Encoder.Sheet.Video"),
        lKilnWord("Encoder.Sheet.Audio"),
        lKilnWord("Encoder.Field.Output.Name"),
        lKilnWord("Encoder.Field.Output.Elements"),
        lKilnWord("Encoder.Field.Output.Location"),
        lKilnWord("Encoder.Location.Browse"),
        lKilnWord("Encoder.Location.Choose"),
        lKilnWord("Encoder.Field.Output.Container"),
        lKilnWord("Encoder.Field.Output.Extension"),
        lKilnWord("Encoder.Field.Output.Collision"),
        lKilnWord("Encoder.Video.Field.Mode"),
        lKilnWord("Encoder.Video.Field.Encoder"),
        lKilnWord("Encoder.Video.Field.RateControl"),
        lKilnWord("Encoder.Audio.Field.Mode"),
        lKilnWord("Encoder.Audio.Field.Encoder"),
        lKilnWord("Encoder.Audio.Field.RateControl"),
        lKilnWord("Encoder.Button.Verify"),
        lKilnWord("Encoder.Button.Result"),
        "Tune",
        lKilnWord("Encoder.Video.Field.Size"),
        lKilnWord("Encoder.Video.Orientation"),
        lKilnWord("Encoder.Video.Field.Reactive"),
        lKilnWord("Encoder.Video.Field.FPS"),
        lKilnWord("Encoder.Video.Field.PixelFormat"),
        lKilnWord("Encoder.Audio.Field.Stream"),
        lKilnWord("Encoder.Audio.Field.SampleRate"),
        lKilnWord("Encoder.Audio.Field.Channels"));

    internal static void QKilnOptionBuild(QKilnEntrance qKilnEntrance, Func<string, string> lKilnWord)
    {
        string lKilnBackspace = lKilnWord("Encoder.Field.Output.Backspace");
        string lKilnDeleteLabel = lKilnWord("Encoder.Field.Output.Delete");
        string lKilnPrompt = lKilnWord("Encoder.Field.Output.OperatorCount");

        qKilnEntrance.QKilnTokenList.Clear();
        foreach (string lKilnToken in QKilnSpan.QKilnTokens)
        {
            qKilnEntrance.QKilnTokenList.Add(
                new QKilnToken(lKilnToken, lKilnWord("Encoder.Field.Output." + lKilnToken)));
        }

        qKilnEntrance.QKilnTokenList.Add(new QKilnToken(
            "Backspace",
            lKilnBackspace,
            true,
            string.Format(CultureInfo.CurrentCulture, lKilnPrompt, lKilnBackspace)));
        qKilnEntrance.QKilnTokenList.Add(new QKilnToken(
            "Delete",
            lKilnDeleteLabel,
            true,
            string.Format(CultureInfo.CurrentCulture, lKilnPrompt, lKilnDeleteLabel)));

        _ = QKilnCollectionSync(
            qKilnEntrance.QKilnPictureBand,
            [
                new QKilnOption("copy", lKilnWord("Encoder.Codec.Copy")),
                new QKilnOption("encode", lKilnWord("Encoder.Codec.Encode")),
            ]);
        _ = QKilnCollectionSync(
            qKilnEntrance.QKilnSoundBand,
            [
                new QKilnOption("copy", lKilnWord("Encoder.Codec.Copy")),
                new QKilnOption("encode", lKilnWord("Encoder.Codec.Encode")),
                new QKilnOption("exclude", lKilnWord("Encoder.Stream.Exclude")),
            ]);
        _ = QKilnCollectionSync(
            qKilnEntrance.QKilnStreamList,
            [
                new QKilnOption("first", lKilnWord("Encoder.Stream.FirstAudio")),
                new QKilnOption("all", lKilnWord("Encoder.Stream.AllAudio")),
                new QKilnOption("exclude", lKilnWord("Encoder.Stream.Exclude")),
            ]);
        _ = QKilnCollectionSync(
            qKilnEntrance.QKilnPixelList,
            QKilnPixelFormats
                .Select(lKilnItem => new QKilnOption(lKilnItem.Key, lKilnWord(lKilnItem.Resource)))
                .ToArray());
    }

    internal static QKilnCoder[] QKilnCoderBuild(bool lKilnPicture, string lKilnValue)
    {
        string[] lKilnBase = lKilnPicture ? QKilnPictureEncoders : QKilnSoundEncoders;
        IEnumerable<string> lKilnSource = string.IsNullOrWhiteSpace(lKilnValue)
            || lKilnBase.Any(lKilnItem => string.Equals(lKilnItem, lKilnValue, StringComparison.OrdinalIgnoreCase))
            ? lKilnBase
            : lKilnBase.Append(lKilnValue);
        return lKilnSource.Select(QKilnCoderSplit).ToArray();
    }

    internal static QKilnCoder QKilnCoderSplit(string lKilnEntry)
    {
        int lKilnIndex = lKilnEntry.LastIndexOf(QKilnCoderSeparator, StringComparison.Ordinal);
        return lKilnIndex >= 0
            ? new QKilnCoder(
                lKilnEntry,
                lKilnEntry.Substring(0, lKilnIndex),
                lKilnEntry.Substring(lKilnIndex + QKilnCoderSeparator.Length),
                true)
            : new QKilnCoder(lKilnEntry, lKilnEntry, string.Empty, false);
    }

    internal static bool QKilnCollectionSync<Item>(
        ObservableCollection<Item> lKilnTarget,
        IReadOnlyList<Item> lKilnSource,
        IEqualityComparer<Item>? lKilnOrder = null)
    {
        if (lKilnTarget.SequenceEqual(lKilnSource, lKilnOrder)) { return false; }
        lKilnTarget.Clear();
        foreach (Item lKilnItem in lKilnSource) { lKilnTarget.Add(lKilnItem); }
        return true;
    }

    internal static QKilnOption[] QKilnListBuild(
        Func<string, string> lKilnWord, string lKilnValue, string[] lKilnMenu,
        bool lKilnLocation = false, bool lKilnSource = false) =>
        lKilnMenu.Append(lKilnValue).Distinct().Select(lKilnOption => new QKilnOption(
            lKilnOption,
            lKilnOption switch
            {
                "Same as source" or "Source folder" => lKilnWord(
                    lKilnLocation ? "Encoder.Location.SourceFolder" : "Encoder.Location.Source"),
                "Custom location" or "Custom folder" => lKilnWord("Encoder.Location.Custom"),
                "Subfolder" => lKilnWord("Encoder.Location.Subfolder"),
                "Sibling" => lKilnWord("Encoder.Location.Sibling"),
                "Overwrite" => lKilnWord("Encoder.Collision.Overwrite"),
                "Rename output" => lKilnWord("Encoder.Collision.RenameOutput"),
                "Rename existing" => lKilnWord("Encoder.Collision.RenameExisting"),
                "" => lKilnWord(lKilnSource ? "Encoder.Location.Source" : "Encoder.Codec.Auto"),
                _ => lKilnOption,
            })).ToArray();
}

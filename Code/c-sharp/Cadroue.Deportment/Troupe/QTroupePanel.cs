using System.Collections.ObjectModel;
using System.Globalization;
using System.Linq;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QTroupePanel
{
    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeStartupItems =
    [
        ("last_session", "Options.Startup.LastSession", "Last session"),
        ("default_tab", "Options.Startup.DefaultTab", "Default tab"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeTabItems =
    [
        ("split", "Terms.Split", "Split"),
        ("edit", "Terms.Edit", "Edit"),
        ("audio", "Terms.Audio", "Audio"),
        ("convert", "Tab.Convert", "Convert"),
        ("merge", "Terms.Merge", "Merge"),
        ("worklist", "Terms.Worklist", "Worklist"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeLayoutItems =
    [
        ("horizontal", "Options.Layout.TabsHorizontal", "Horizontal"),
        ("vertical", "Options.Layout.TabsVertical", "Vertical"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeLanguageItems =
    [
        ("en", "Options.General.LanguageEnglish", "English"),
        ("ko", "Options.General.LanguageKorean", "한국어"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeStorageItems =
    [
        ("file_location", "Options.Record.FileLocation", "File Location"),
        ("workspace", "Options.Record.Workspace", "Workspace"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeEngineItems =
    [
        ("flyleaf", "Options.Playback.EngineFlyleaf", "Flyleaf"),
        ("mpv", "Options.Playback.EngineMpv", "MPV"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeVolumeItems =
    [
        ("unified", "Options.Playback.VolumeUnified", "Unified"),
        ("per_tab", "Options.Playback.VolumePerTab", "Per-tab"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeWheelItems =
    [
        ("seek", "Options.Playback.Seek", "Seek"),
        ("zoom", "Options.Playback.Zoom", "Zoom"),
        ("volume", "Options.Playback.Volume", "Volume"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupeOrderItems =
    [
        ("map_first", "Options.Timeline.MapTop", "Map on top"),
        ("viewfinder_first", "Options.Timeline.ViewfinderTop", "Viewfinder on top"),
    ];

    private static readonly (string Key, string Phrase, string Fallback)[] QTroupePriorityItems =
    [
        ("low", "Options.Work.PriorityLow", "Low"),
        ("normal", "Options.Work.PriorityNormal", "Normal"),
        ("high", "Options.Work.PriorityHigh", "High"),
    ];

    internal static QTroupeCaption QTroupeCaptionBuild(Func<string, string> lTroupePhrase) => new(
        QTroupePhraseRead(lTroupePhrase, "Options.Window.Title", "Options"),
        QTroupePhraseRead(lTroupePhrase, "Options.Button.Apply", "Apply"),
        QTroupePhraseRead(lTroupePhrase, "Options.Button.OK", "OK"),
        QTroupePhraseRead(lTroupePhrase, "Options.Button.Cancel", "Cancel"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Browse", "Browse"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Open", "Open"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Diagnosis", "Diagnosis"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.ClearDone", "Clear work records"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.ClearWorkspace", "Reset workspace"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.ClearFileRecord", "Clear file records"),
        QTroupePhraseRead(lTroupePhrase, "Options.Sheet.General", "General"),
        QTroupePhraseRead(lTroupePhrase, "Options.Sheet.System", "System"),
        QTroupePhraseRead(lTroupePhrase, "Options.Sheet.Playback", "Playback"),
        QTroupePhraseRead(lTroupePhrase, "Options.Sheet.Timeline", "Timeline"),
        QTroupePhraseRead(lTroupePhrase, "Options.Sheet.Work", "Work"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Location", "Location"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.OpenWith", "Open with"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.DefaultTabs", "Default tab"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Tabs", "Tabs"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Language", "Language"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Maintenance", "Maintenance"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.CleanupDays", "Older than"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Engine", "Engine"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.VolumeMode", "Volume mode"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.DefaultVolume", "Default volume"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.StripOrder", "Strip order"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.Palette", "Palette"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.RetryLimit", "Retry limit"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.PriorityEncode", "FFmpeg encoding"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.PriorityKeyframe", "Keyframe search"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.PriorityWaveform", "Waveform"),
        QTroupePhraseRead(lTroupePhrase, "Options.Startup.OpenLastMedia", "Open the last media on startup"),
        QTroupePhraseRead(lTroupePhrase, "Options.Confirm.Ask", "Ask before a destructive action"),
        QTroupePhraseRead(
            lTroupePhrase, "Options.Relay.ClearCheck", "Remove each File from its own tab once it has been relayed"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.CleanupCheck", "Automatically delete old work records"),
        QTroupePhraseRead(
            lTroupePhrase, "Options.Playback.AutoplayCheck", "Start playing as soon as a media file loads"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.DragPause", "Pause while dragging the timeline"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.OverlapCheck", "Allow sections to overlap"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.WaveformCheck", "Show audio waveforms"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.FailurePause", "Pause the queue when a job fails"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.RetryCheck", "Retry a failed job"));

    internal static QTroupePlate QTroupePlateBuild(Func<string, string> lTroupePhrase) => new(
        QTroupePhraseRead(lTroupePhrase, "Options.General.Startup", "Startup"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Confirm", "Confirm"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Relay", "Relay"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Layout", "Layout"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.Language", "Language"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.FFmpeg", "FFmpeg"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.Workspace", "Workspace"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.WorkRecord", "Work records"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.FileRecord", "File records"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Preview", "Preview"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Autoplay", "Autoplay"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.VolumePlate", "Volume"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Mousewheel", "Mousewheel"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Dragging", "Dragging"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.Order", "Timeline order"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.KeyframeSpacing", "Keyframe spacing"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.KeyframeDelay", "Keyframe scan delay"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.Overlapping", "Overlapping"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.Waveform", "Waveform"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.SectionPalette", "Section colour palette"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.Failure", "Failure"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.Priority", "Priority"));

    internal static QTroupeNotice QTroupeNoticeBuild(Func<string, string> lTroupePhrase) => new(
        QTroupePhraseRead(
            lTroupePhrase,
            "Options.General.DestructiveNotice",
            "Clearing Sections, clearing done Jobs, and removing all queued items."),
        QTroupePhraseRead(
            lTroupePhrase,
            "Options.General.RelayClearNotice",
            "When a File is relayed onward, it is removed from the tab it came from."),
        QTroupePhraseRead(lTroupePhrase, "Options.General.LastMedia", "Last media"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.DestructiveActions", "Destructive actions"),
        QTroupePhraseRead(lTroupePhrase, "Options.General.RelayClear", "Clear on relay"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.CurrentSize", "Current size"),
        QTroupePhraseRead(lTroupePhrase, "Options.System.AutoDelete", "Automatic cleanup"),
        QTroupePhraseRead(
            lTroupePhrase, "Options.System.CleanupNotice", "Scheduled and running Work is never removed."),
        QTroupePhraseRead(
            lTroupePhrase,
            "Options.System.FileRecordScope",
            "Applies to newly saved records; existing records are kept where they are."),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.MpvEditNotice", "MPV is used only in Edit tabs."),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.Autoplay", "Autoplay"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.OverTimeline", "Over the timeline"),
        QTroupePhraseRead(lTroupePhrase, "Options.Playback.WhileDragging", "While dragging"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.Minimum", "Minimum"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.KeyframeDelayLabel", "Delay"),
        QTroupePhraseRead(
            lTroupePhrase,
            "Options.Timeline.KeyframeDelayNotice",
            "How long to wait after the cursor stops moving before scanning keyframes."),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.OverlappingSections", "Overlapping sections"),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.ShowWaveforms", "Show waveforms"),
        QTroupePhraseRead(
            lTroupePhrase, "Options.Timeline.WaveformNotice", "New panels start with this setting."),
        QTroupePhraseRead(lTroupePhrase, "Options.Timeline.LoadTooltip", "Load a palette from a JSON file"),
        QTroupePhraseRead(
            lTroupePhrase, "Options.Timeline.SaveTooltip", "Save the selected palette to a JSON file"),
        QTroupePhraseRead(lTroupePhrase, "Terms.Remove", "Remove"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.OnFailure", "On failure"),
        QTroupePhraseRead(lTroupePhrase, "Options.Work.Retry", "Retry"));

    internal static void QTroupeOptionBuild(
        QTroupeEntrance qTroupeEntrance,
        Func<string, string> lTroupePhrase,
        string lTroupeTabs,
        Action qTroupeTabAction)
    {
        qTroupeEntrance.QTroupeCaption = QTroupeCaptionBuild(lTroupePhrase);
        qTroupeEntrance.QTroupePlate = QTroupePlateBuild(lTroupePhrase);
        qTroupeEntrance.QTroupeNotice = QTroupeNoticeBuild(lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeStartupList, QTroupeStartupItems, lTroupePhrase);
        QTroupeTabBuild(qTroupeEntrance.QTroupeTabList, lTroupePhrase, lTroupeTabs, qTroupeTabAction);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeLayoutList, QTroupeLayoutItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeLanguageList, QTroupeLanguageItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeStorageList, QTroupeStorageItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeEngineList, QTroupeEngineItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeVolumeList, QTroupeVolumeItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeWheelList, QTroupeWheelItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupeOrderList, QTroupeOrderItems, lTroupePhrase);
        QTroupeOptionAdd(qTroupeEntrance.QTroupePriorityList, QTroupePriorityItems, lTroupePhrase);
    }

    internal static void QTroupeTabBuild(
        ObservableCollection<QTroupeTabItem> lTroupeTarget,
        Func<string, string> lTroupePhrase,
        string lTroupeTabs,
        Action qTroupeTabAction)
    {
        HashSet<string> lTroupeChosen = new(
            (lTroupeTabs ?? string.Empty)
                .Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries),
            StringComparer.OrdinalIgnoreCase);
        lTroupeTarget.Clear();
        foreach ((string lTroupeKey, string lTroupePhraseKey, string lTroupeFallback) in QTroupeTabItems)
        {
            lTroupeTarget.Add(new QTroupeTabItem(
                lTroupeKey,
                QTroupePhraseRead(lTroupePhrase, lTroupePhraseKey, lTroupeFallback),
                lTroupeChosen.Contains(lTroupeKey),
                qTroupeTabAction));
        }
    }

    internal static void QTroupePaletteBuild(
        ObservableCollection<QTroupePaletteItem> lTroupeTarget,
        LSpectrumEntry[] lTroupeEntries,
        Func<string, string> lTroupePhrase)
    {
        string lTroupeTipTemplate = QTroupePhraseRead(
            lTroupePhrase, "Options.Timeline.RemoveTooltip", "Remove '{0}'");
        lTroupeTarget.Clear();
        foreach (LSpectrumEntry lTroupeEntry in lTroupeEntries)
        {
            string lTroupeLabel = lTroupeEntry.LSpectrumStockFlag
                ? QTroupePhraseRead(
                    lTroupePhrase,
                    "Options.Timeline.Palette" + lTroupeEntry.LSpectrumEntryKey,
                    lTroupeEntry.LSpectrumEntryKey)
                : lTroupeEntry.LSpectrumEntryKey;
            string lTroupeTip = string.Format(CultureInfo.CurrentCulture, lTroupeTipTemplate, lTroupeLabel);
            lTroupeTarget.Add(new QTroupePaletteItem(
                lTroupeEntry.LSpectrumEntryKey,
                lTroupeLabel,
                lTroupeEntry.LSpectrumColors,
                lTroupeEntry.LSpectrumRemovableFlag,
                lTroupeEntry.LSpectrumStockFlag,
                lTroupeTip));
        }
    }

    internal static string QTroupePaletteResolve(
        ObservableCollection<QTroupePaletteItem> lTroupeItems, string lTroupeValue, string lTroupeDefault) =>
        QTroupeKeyResolve(lTroupeItems, lTroupeItem => lTroupeItem.QTroupePaletteKey, lTroupeValue, lTroupeDefault);

    internal static string QTroupeOptionResolve(
        ObservableCollection<QTroupeOption> lTroupeItems, string lTroupeValue, string lTroupeDefault) =>
        QTroupeKeyResolve(lTroupeItems, lTroupeItem => lTroupeItem.QTroupeOptionKey, lTroupeValue, lTroupeDefault);

    private static string QTroupeKeyResolve<Item>(
        ObservableCollection<Item> lTroupeItems,
        Func<Item, string> lTroupeSelector,
        string lTroupeValue,
        string lTroupeDefault)
    {
        string lTroupeTarget = string.IsNullOrWhiteSpace(lTroupeValue) ? lTroupeDefault : lTroupeValue;
        return lTroupeItems
            .Select(lTroupeSelector)
            .FirstOrDefault(lTroupeKey => string.Equals(lTroupeKey, lTroupeTarget, StringComparison.OrdinalIgnoreCase))
            ?? (lTroupeItems.FirstOrDefault() is { } lTroupeFallback
                ? lTroupeSelector(lTroupeFallback)
                : lTroupeDefault);
    }

    internal static string QTroupePhraseRead(
        Func<string, string> lTroupePhrase, string lTroupeKey, string lTroupeFallback)
    {
        string lTroupeValue = lTroupePhrase(lTroupeKey);
        return string.IsNullOrWhiteSpace(lTroupeValue) || lTroupeValue == lTroupeKey ? lTroupeFallback : lTroupeValue;
    }

    private static void QTroupeOptionAdd(
        ObservableCollection<QTroupeOption> lTroupeTarget,
        (string Key, string Phrase, string Fallback)[] lTroupeItems,
        Func<string, string> lTroupePhrase)
    {
        lTroupeTarget.Clear();
        foreach ((string lTroupeKey, string lTroupePhraseKey, string lTroupeFallback) in lTroupeItems)
        {
            lTroupeTarget.Add(
                new QTroupeOption(lTroupeKey, QTroupePhraseRead(lTroupePhrase, lTroupePhraseKey, lTroupeFallback)));
        }
    }
}

using System.Text.Json.Serialization;

namespace Cadroue.Capsule;

public enum LCellarWindow
{
    [JsonStringEnumMemberName("LCellarWindowAbout")]
    LCellarAboutFrame,
    [JsonStringEnumMemberName("LCellarWindowDiagnosis")]
    LCellarDiagnosticFrame,
    [JsonStringEnumMemberName("LCellarWindowVerdict")]
    LCellarResultFrame,
    [JsonStringEnumMemberName("LCellarWindowEncoder")]
    LCellarEncodingFrame,
    [JsonStringEnumMemberName("LCellarWindowSpectrum")]
    LCellarAudioFrame,
    [JsonStringEnumMemberName("LCellarWindowLoupe")]
    LCellarZoomFrame,
    [JsonStringEnumMemberName("LCellarWindowDialog")]
    LCellarPromptFrame,
    [JsonStringEnumMemberName("LCellarWindowLog")]
    LCellarJournalFrame,
    [JsonStringEnumMemberName("LCellarWindowShortcut")]
    LCellarChordFrame,
    [JsonStringEnumMemberName("LCellarWindowOptions")]
    LCellarOptionFrame,
    [JsonStringEnumMemberName("LCellarWindowMain")]
    LCellarMainFrame,
}

public enum LCellarLoupe
{
    [JsonStringEnumMemberName("LCellarLoupeOff")]
    LCellarHiddenOverlay,
    [JsonStringEnumMemberName("LCellarLoupeOwner")]
    LCellarOwnerOverlay,
    [JsonStringEnumMemberName("LCellarLoupeTop")]
    LCellarTopOverlay,
}

public abstract record LCellarEntry;

public sealed record LCellarPlacement(
    [property: JsonPropertyName("LCellarPlacementWindow")] LCellarWindow LCellarPlacementTarget,
    [property: JsonPropertyName("LCellarPlacementLeft")] double? LCellarPlacementAbscissa,
    [property: JsonPropertyName("LCellarPlacementTop")] double? LCellarPlacementOrdinate,
    double LCellarPlacementWidth,
    double LCellarPlacementHeight) : LCellarEntry;

public sealed record LCellarFlow(
    [property: JsonPropertyName("LCellarFlowHeight")] double LCellarLayoutHeight) : LCellarEntry;

public sealed record LCellarFloat(
    [property: JsonPropertyName("LCellarFloatLoupe")] LCellarLoupe LCellarFloatOverlay) : LCellarEntry;

public sealed record LCellarShelf(
    [property: JsonPropertyName("LCellarShelfKey")] string LCellarGroupKey,
    [property: JsonPropertyName("LCellarShelfCollapsed")] bool LCellarGroupCollapse) : LCellarEntry;

public sealed record LCellarCompletion(
    [property: JsonPropertyName("LCellarCompletionCollapsed")] bool LCellarCompletionCollapse) : LCellarEntry;

public sealed record LCellarPane(
    string LCellarPaneScene,
    int LCellarPaneTab,
    int LCellarPanePanel,
    double LCellarPaneWidth) : LCellarEntry;

public enum LCellarFinding
{
    LCellarFindingFound,
    LCellarFindingAbsence,
    LCellarFindingSpoilage,
    LCellarFindingDenial,
}

public sealed record LCellarLookup<Entry>(
    Entry? LCellarLookupEntry,
    LCellarFinding LCellarLookupFinding,
    string LCellarLookupRefusal) where Entry : LCellarEntry;

public enum LCellarVerdict
{
    LCellarStatusSuccess,
    LCellarStatusSpoilage,
    LCellarStatusDenial,
    LCellarStatusRefusal,
}

public sealed record LCellarReceipt(LCellarVerdict LCellarReceiptStatus);

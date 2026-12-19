namespace Cadroue.Deportment;

internal static class QVitrinePanel
{
    internal static QVitrineCaption QVitrineCaptionBuild(
        Func<string, string> lVitrinePhrase, string lVitrineLibrary) =>
        new(
            lVitrinePhrase("Processing.Engine.Flyleaf"),
            lVitrinePhrase("Processing.Engine.FlyleafTooltip"),
            lVitrinePhrase("Processing.Engine.Mpv"),
            lVitrinePhrase(string.IsNullOrWhiteSpace(lVitrineLibrary)
                ? "Processing.Engine.MpvMissing"
                : "Processing.Engine.MpvTooltip"),
            lVitrinePhrase("Viewer.Unload.Tooltip"),
            lVitrinePhrase("Viewer.Preview.Tooltip"));
}

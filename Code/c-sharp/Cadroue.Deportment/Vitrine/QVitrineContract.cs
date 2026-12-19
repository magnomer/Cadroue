namespace Cadroue.Deportment;

public sealed record QVitrineSurface(
    object? QVitrineSurfaceOverlay,
    double QVitrineSurfaceWidth,
    double QVitrineSurfaceHeight);

public sealed record QVitrineCaption(
    string QVitrineFlyleafLabel = "",
    string QVitrineFlyleafTip = "",
    string QVitrineSystemLabel = "",
    string QVitrineSystemTip = "",
    string QVitrineUnloadTip = "",
    string QVitrinePreviewTip = "");

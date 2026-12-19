using Cadroue.Capsule;

namespace Cadroue.Deportment;

public enum QCasementKind
{
    QCasementAboutFrame,
    QCasementDiagnosticFrame,
    QCasementPromptFrame,
    QCasementJournalFrame,
    QCasementChordFrame,
    QCasementOptionFrame,
    QCasementEncodingFrame,
    QCasementResultFrame,
    QCasementMonitorFrame,
    QCasementPreviewFrame,
}

public enum QCasementFloat
{
    QCasementFloatConcealment,
    QCasementFloatOwner,
    QCasementFloatTop,
}

public sealed record QCasementOption(
    bool QCasementModalState = false,
    bool QCasementTintState = false,
    LCellarWindow? QCasementPlacementTarget = null,
    bool QCasementClampState = false,
    bool QCasementCenterState = false,
    Action? QCasementCloseHandler = null);

public sealed record QCasementMetric(
    double QCasementMinimumWidth,
    double QCasementMinimumHeight,
    double QCasementMaximumWidth,
    double QCasementMaximumHeight,
    object? QCasementMetricFocus);

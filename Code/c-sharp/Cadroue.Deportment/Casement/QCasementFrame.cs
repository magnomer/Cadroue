namespace Cadroue.Deportment;

internal sealed class QCasementFrame(QCasementOption lCasementOption)
{
    internal QCasementOption QCasementFrameOption { get; } = lCasementOption;
    internal nint QCasementFramePointer { get; set; }
    internal Action? QCasementActivateHandler { get; set; }
    internal Action? QCasementCloseHandler { get; set; }
    internal QCasementFloat? QCasementFrameFloat { get; set; }
    internal bool QCasementFrameLimit { get; set; }
    internal bool QCasementFrameTint { get; set; }
    internal bool QCasementLoadState { get; set; }
    internal bool QCasementRestoreState { get; set; }
}

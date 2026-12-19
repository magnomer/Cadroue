using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PSSpyglassWindow : Window
{
    public PSSpyglassWindow() => InitializeComponent();

    private void PSSpyglassSizeUpdate(object lSender, SizeChangedEventArgs lSpyglassEvent) =>
        QSpyglassEntrance.QSpyglassSizeSet(
            DataContext, PSSpyglassBeforeCanvas.ActualWidth, PSSpyglassBeforeCanvas.ActualHeight);

    private void PSSpyglassBeforeStart(object lSender, MouseButtonEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasStart(PSSpyglassBeforeCanvas, lSpyglassEvent);

    private void PSSpyglassBeforeMove(object lSender, MouseEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasMove(PSSpyglassBeforeCanvas, lSpyglassEvent);

    private void PSSpyglassBeforeRelease(object lSender, MouseButtonEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasRelease(PSSpyglassBeforeCanvas, lSpyglassEvent);

    private void PSSpyglassAfterStart(object lSender, MouseButtonEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasStart(PSSpyglassAfterCanvas, lSpyglassEvent);

    private void PSSpyglassAfterMove(object lSender, MouseEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasMove(PSSpyglassAfterCanvas, lSpyglassEvent);

    private void PSSpyglassAfterRelease(object lSender, MouseButtonEventArgs lSpyglassEvent) =>
        PSSpyglassCanvasRelease(PSSpyglassAfterCanvas, lSpyglassEvent);

    private void PSSpyglassScrubStop(object lSender, MouseEventArgs lSpyglassEvent) =>
        QSpyglassEntrance.QSpyglassScrubCancel(DataContext);

    private void PSSpyglassCanvasStart(Canvas lSpyglassCanvas, MouseButtonEventArgs lSpyglassEvent)
    {
        QSpyglassEntrance.QSpyglassScrubStart(
            DataContext,
            lSpyglassEvent.GetPosition(lSpyglassCanvas).X,
            lSpyglassCanvas.ActualWidth,
            lSpyglassCanvas.CaptureMouse);
        lSpyglassEvent.Handled = true;
    }

    private void PSSpyglassCanvasMove(Canvas lSpyglassCanvas, MouseEventArgs lSpyglassEvent) =>
        QSpyglassEntrance.QSpyglassScrubMove(
            DataContext, lSpyglassEvent.GetPosition(lSpyglassCanvas).X, lSpyglassCanvas.ActualWidth);

    private void PSSpyglassCanvasRelease(Canvas lSpyglassCanvas, MouseButtonEventArgs lSpyglassEvent)
    {
        QSpyglassEntrance.QSpyglassScrubFinish(
            DataContext, lSpyglassEvent.GetPosition(lSpyglassCanvas).X, lSpyglassCanvas.ActualWidth);
        lSpyglassCanvas.ReleaseMouseCapture();
        lSpyglassEvent.Handled = true;
    }
}

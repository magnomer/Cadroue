using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PMonocleCurveView : UserControl
{
    public PMonocleCurveView() => InitializeComponent();

    private void PMonocleSurfaceStart(object lSender, MouseButtonEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleCurveStart(
            DataContext,
            lMonocleEvent.GetPosition(PMonocleSurface).X,
            lMonocleEvent.GetPosition(PMonocleSurface).Y,
            PMonocleSurface.CaptureMouse,
            PMonocleSurface.ReleaseMouseCapture,
            () => { lMonocleEvent.Handled = true; });

    private void PMonocleSurfaceMove(object lSender, MouseEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleCurveMove(
            DataContext,
            lMonocleEvent.GetPosition(PMonocleSurface).X,
            lMonocleEvent.GetPosition(PMonocleSurface).Y,
            lMonocleEvent.LeftButton.ToString(),
            PMonocleSurface.ReleaseMouseCapture);

    private void PMonocleSurfaceRelease(object lSender, MouseButtonEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleCurveFinish(
            DataContext,
            PMonocleSurface.ReleaseMouseCapture,
            () => { lMonocleEvent.Handled = true; });

    private void PMonocleSurfaceCancel(object lSender, MouseEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleCurveCancel(DataContext);
}

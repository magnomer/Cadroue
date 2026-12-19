using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PVernierView : UserControl
{
    public PVernierView() => InitializeComponent();

    private void PVernierWheelHandle(object lSender, MouseWheelEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierWheelHandle(
            DataContext, lVernierEvent.Delta, () => { lVernierEvent.Handled = true; });

    private void PVernierMapUpdate(object lSender, SizeChangedEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierMapSet(DataContext, PFlowMap.ActualWidth, PFlowMap.ActualHeight);

    private void PVernierRulerUpdate(object lSender, SizeChangedEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierRulerSet(DataContext, PFlowViewfinder.ActualWidth, PFlowViewfinder.ActualHeight);

    private void PVernierMapStart(object lSender, MouseButtonEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragStart(
            DataContext, true, lVernierEvent.GetPosition(PFlowMap).X, PFlowMap.CaptureMouse);

    private void PVernierMapMove(object lSender, MouseEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragMove(DataContext, true, lVernierEvent.GetPosition(PFlowMap).X);

    private void PVernierMapRelease(object lSender, MouseButtonEventArgs lVernierEvent)
    {
        QVernierEntrance.QVernierDragFinish(DataContext, true, lVernierEvent.GetPosition(PFlowMap).X);
        PFlowMap.ReleaseMouseCapture();
    }

    private void PVernierMapCancel(object lSender, MouseEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragFinish(DataContext, true, lVernierEvent.GetPosition(PFlowMap).X);

    private void PVernierRulerStart(object lSender, MouseButtonEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragStart(
            DataContext, false, lVernierEvent.GetPosition(PFlowViewfinder).X, PFlowViewfinder.CaptureMouse);

    private void PVernierRulerMove(object lSender, MouseEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragMove(DataContext, false, lVernierEvent.GetPosition(PFlowViewfinder).X);

    private void PVernierRulerRelease(object lSender, MouseButtonEventArgs lVernierEvent)
    {
        QVernierEntrance.QVernierDragFinish(DataContext, false, lVernierEvent.GetPosition(PFlowViewfinder).X);
        PFlowViewfinder.ReleaseMouseCapture();
    }

    private void PVernierRulerCancel(object lSender, MouseEventArgs lVernierEvent) =>
        QVernierEntrance.QVernierDragFinish(DataContext, false, lVernierEvent.GetPosition(PFlowViewfinder).X);
}

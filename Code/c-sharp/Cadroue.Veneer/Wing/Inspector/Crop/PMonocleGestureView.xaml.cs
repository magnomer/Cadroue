using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PMonocleGestureView : UserControl
{
    public PMonocleGestureView() => InitializeComponent();

    private void PMonocleStageHandle(object lSender, RoutedEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleStageSet(DataContext, ActualWidth, ActualHeight, IsVisible);

    private void PMonocleVisibilityHandle(object lSender, DependencyPropertyChangedEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleStageSet(DataContext, ActualWidth, ActualHeight, IsVisible);

    private void PMonocleCancelHandle(object? lSender, EventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleGestureCancel(DataContext);

    private void PMonoclePressHandle(object lSender, MouseButtonEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleGestureStart(
            DataContext,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).X,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).Y,
            PMonocleGestureCanvas.CaptureMouse,
            () => { lMonocleEvent.Handled = true; });

    private void PMonocleMoveHandle(object lSender, MouseEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleGestureMove(
            DataContext,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).X,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).Y);

    private void PMonocleReleaseHandle(object lSender, MouseButtonEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleGestureRelease(
            DataContext,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).X,
            lMonocleEvent.GetPosition(PMonocleGestureCanvas).Y,
            PMonocleGestureCanvas.ReleaseMouseCapture,
            () => { lMonocleEvent.Handled = true; });
}

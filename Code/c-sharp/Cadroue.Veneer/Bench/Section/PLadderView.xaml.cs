using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PLadderView : UserControl
{
    public PLadderView() => InitializeComponent();

    private void PLadderPressHandle(object lSender, MouseButtonEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderRowHandle(
            DataContext,
            lLadderEvent.ClickCount,
            lLadderEvent.GetPosition(PLadderRows).X,
            lLadderEvent.GetPosition(PLadderRows).Y,
            Keyboard.Modifiers.ToString(),
            () => { lLadderEvent.Handled = true; },
            PLadderRows.CaptureMouse,
            PLadderRows.ReleaseMouseCapture);

    private void PLadderPanelHandle(object lSender, MouseButtonEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderPanelHandle(DataContext);

    private void PLadderMoveHandle(object lSender, MouseEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderDragMove(
            DataContext,
            lLadderEvent.GetPosition(PLadderRows).X,
            lLadderEvent.GetPosition(PLadderRows).Y,
            lLadderEvent.LeftButton.ToString(),
            PLadderRows.ActualHeight);

    private void PLadderReleaseHandle(object lSender, MouseButtonEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderDragRelease(
            DataContext,
            lLadderEvent.GetPosition(PLadderRows).Y,
            PLadderRows.ActualHeight);

    private void PLadderCaptureHandle(object lSender, MouseEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderDragCancel(DataContext);
}

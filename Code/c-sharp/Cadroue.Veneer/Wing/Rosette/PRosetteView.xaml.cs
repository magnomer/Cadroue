using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PRosetteView : UserControl
{
    public PRosetteView() => InitializeComponent();

    private void PRosetteWheelStart(object lSender, MouseButtonEventArgs lRosetteEvent) =>
        QRosetteEntrance.QRosetteDragStart(
            DataContext,
            lRosetteEvent.GetPosition(PRosetteWheel).X,
            lRosetteEvent.GetPosition(PRosetteWheel).Y,
            PRosetteWheel.CaptureMouse);

    private void PRosetteWheelMove(object lSender, MouseEventArgs lRosetteEvent) =>
        QRosetteEntrance.QRosetteDragMove(
            DataContext,
            lRosetteEvent.GetPosition(PRosetteWheel).X,
            lRosetteEvent.GetPosition(PRosetteWheel).Y,
            lRosetteEvent.LeftButton.ToString());

    private void PRosetteWheelRelease(object lSender, MouseButtonEventArgs lRosetteEvent) =>
        QRosetteEntrance.QRosetteDragFinish(
            DataContext,
            lRosetteEvent.GetPosition(PRosetteWheel).X,
            lRosetteEvent.GetPosition(PRosetteWheel).Y,
            PRosetteWheel.ReleaseMouseCapture);

    private void PRosetteWheelCancel(object lSender, MouseEventArgs lRosetteEvent) =>
        QRosetteEntrance.QRosetteDragCancel(DataContext);
}

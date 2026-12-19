using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PWeirView : UserControl
{
    public PWeirView()
    {
        InitializeComponent();
        PWeirMenu.PlacementTarget = PWeirAddButton;
    }

    private void PWeirPressHandle(object lSender, MouseButtonEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirDragStart(
            DataContext,
            lWeirEvent.GetPosition(PWeirBody).X,
            lWeirEvent.GetPosition(PWeirBody).Y);

    private void PWeirMoveHandle(object lSender, MouseEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirDragMove(
            DataContext,
            lWeirEvent.LeftButton.ToString(),
            lWeirEvent.GetPosition(PWeirBody).X,
            lWeirEvent.GetPosition(PWeirBody).Y,
            lWeirEvent.GetPosition(PWeirRuleList).Y,
            lWeirIndex => PWeirRuleList.ItemContainerGenerator.ContainerFromIndex(lWeirIndex) as UIElement,
            lWeirItem => (
                lWeirItem.TranslatePoint(new Point(0, 0), PWeirRuleList).Y,
                lWeirItem.RenderSize.Height),
            PWeirGhostShow,
            PWeirGhostMove);

    private void PWeirReleaseHandle(object lSender, MouseButtonEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirDragRelease(DataContext, PWeirRuleList.ReleaseMouseCapture);

    private void PWeirCaptureHandle(object lSender, MouseEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirDragCancel(DataContext, PWeirRuleList.ReleaseMouseCapture);

    private void PWeirGhostShow(UIElement lWeirRow)
    {
        PWeirGhostFrame.Width = lWeirRow.RenderSize.Width;
        PWeirGhostFrame.Height = lWeirRow.RenderSize.Height;
        PWeirGhostFrame.Background = new VisualBrush(lWeirRow);
        _ = PWeirRuleList.CaptureMouse();
    }

    private void PWeirGhostMove(double lWeirAbscissa, double lWeirOrdinate)
    {
        Canvas.SetLeft(PWeirGhostFrame, lWeirAbscissa);
        Canvas.SetTop(PWeirGhostFrame, lWeirOrdinate);
    }
}

using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PGantryView : UserControl
{
    public PGantryView()
    {
        InitializeComponent();
        PGantryMenu.PlacementTarget = PGantryAddButton;
    }

    private void PGantryPressHandle(object lSender, MouseButtonEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryPressHandle(
            DataContext,
            lGantryEvent.ClickCount,
            lGantryEvent.GetPosition(PGantryItems).X,
            lGantryEvent.GetPosition(PGantryItems).Y,
            () => { lGantryEvent.Handled = true; },
            PGantryItems.CaptureMouse,
            PGantryItems.ReleaseMouseCapture);

    private void PGantryMoveHandle(object lSender, MouseEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryDragMove(
            DataContext,
            lGantryEvent.GetPosition(PGantryItems).X,
            lGantryEvent.GetPosition(PGantryItems).Y,
            lGantryEvent.GetPosition(Window.GetWindow(this)).X,
            lGantryEvent.GetPosition(Window.GetWindow(this)).Y,
            lGantryEvent.LeftButton.ToString());

    private void PGantryReleaseHandle(object lSender, MouseButtonEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryDragRelease(
            DataContext,
            lGantryEvent.GetPosition(PGantryItems).X,
            lGantryEvent.GetPosition(PGantryItems).Y,
            lGantryIndex => PGantryItems.ItemContainerGenerator.ContainerFromIndex(lGantryIndex) as UIElement,
            lGantryItem =>
            {
                Point lGantryEdge = lGantryItem.TranslatePoint(
                    new Point(lGantryItem.RenderSize.Width, lGantryItem.RenderSize.Height), PGantryItems);
                return (lGantryEdge.X, lGantryEdge.Y);
            });

    private void PGantryCaptureHandle(object lSender, MouseEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryDragCancel(DataContext);
}

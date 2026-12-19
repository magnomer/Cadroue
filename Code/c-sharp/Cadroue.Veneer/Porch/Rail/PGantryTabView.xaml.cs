using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PGantryTabView : UserControl
{
    public PGantryTabView() => InitializeComponent();

    private void PGantryEnterHandle(object lSender, MouseEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryHoverSet(PGantryFrame.Tag, DataContext);

    private void PGantryExitHandle(object lSender, MouseEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryHoverClear(PGantryFrame.Tag, DataContext);

    private void PGantryLabelHandle(object lSender, MouseButtonEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryLabelHandle(
            PGantryFrame.Tag,
            DataContext,
            lGantryEvent.ClickCount,
            () => { lGantryEvent.Handled = true; });

    private void PGantryPressHandle(object lSender, MouseButtonEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryPressPrepare(
            PGantryFrame.Tag,
            DataContext,
            lGantryEvent.GetPosition(PGantryFrame).X,
            lGantryEvent.GetPosition(PGantryFrame).Y,
            PGantryFrame.ActualWidth,
            PGantryFrame.ActualHeight,
            PGantryFrame.BringIntoView,
            () => _ = PGantryFrame.Focus());

    private void PGantryFocusHandle(object lSender, DependencyPropertyChangedEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryFocusApply(
            PGantryFrame.Tag,
            lGantryEvent.NewValue,
            () =>
            {
                _ = PGantryNameBox.Focus();
                PGantryNameBox.SelectAll();
            },
            () => _ = PGantryFrame.Focus(),
            () => PGantryNameBox.IsMouseOver);

    private void PGantryBlurHandle(object lSender, KeyboardFocusChangedEventArgs lGantryEvent) =>
        QGantryEntrance.QGantryBlurHandle(PGantryFrame.Tag);
}

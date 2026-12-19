using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PDeckingSurface : UserControl
{
    public PDeckingSurface() => InitializeComponent();

    private void PDeckingLoadHandle(object lSender, RoutedEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingGridAttach(DataContext, () =>
        [
            PDeckingFileColumn.ActualWidth,
            PDeckingFileGutter.ActualWidth,
            PDeckingSectionColumn.ActualWidth,
            PDeckingSectionGutter.ActualWidth,
            PDeckingStageColumn.ActualWidth,
            PDeckingStageGutter.ActualWidth,
            PDeckingMiddleColumn.ActualWidth,
            PDeckingMiddleGutter.ActualWidth,
            PDeckingViewerColumn.ActualWidth,
            PDeckingViewerGutter.ActualWidth,
            PDeckingExportColumn.ActualWidth,
        ]);

    private void PDeckingUnloadHandle(object lSender, RoutedEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingGridDetach(DataContext);

    private void PDeckingFileMove(object lSender, DragDeltaEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingColumnMove(DataContext, 1, lDeckingEvent.HorizontalChange);

    private void PDeckingSectionMove(object lSender, DragDeltaEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingColumnMove(DataContext, 3, lDeckingEvent.HorizontalChange);

    private void PDeckingStageMove(object lSender, DragDeltaEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingColumnMove(DataContext, 5, lDeckingEvent.HorizontalChange);

    private void PDeckingMiddleMove(object lSender, DragDeltaEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingColumnMove(DataContext, 7, lDeckingEvent.HorizontalChange);

    private void PDeckingViewerMove(object lSender, DragDeltaEventArgs lDeckingEvent) =>
        QDeckingEntrance.QDeckingColumnMove(DataContext, 9, lDeckingEvent.HorizontalChange);
}

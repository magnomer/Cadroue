using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PLadingView : UserControl
{
    public PLadingView() => InitializeComponent();

    private void PLadingLoadHandle(object lSender, RoutedEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingListAttach(DataContext, PLadingList.SelectedItems, PLadingList.SelectAll);

    private void PLadingUnloadHandle(object lSender, RoutedEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingListAttach(DataContext, null, null);

    private void PLadingSelectionHandle(object lSender, SelectionChangedEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingSelectionHandle(
            DataContext, lLadingEvent.AddedItems, lLadingEvent.RemovedItems);

    private void PLadingPressPrepare(object lSender, MouseButtonEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingPressPrepare(
            DataContext,
            lLadingEvent.GetPosition(PLadingList).X,
            lLadingEvent.GetPosition(PLadingList).Y);

    private void PLadingMoveHandle(object lSender, MouseEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingDragMove(
            DataContext,
            lLadingEvent.GetPosition(PLadingList).X,
            lLadingEvent.GetPosition(PLadingList).Y,
            lLadingEvent.LeftButton.ToString(),
            lLadingPayload => DragDrop.DoDragDrop(PLadingList, lLadingPayload, DragDropEffects.Copy));

    private void PLadingReleaseHandle(object lSender, MouseButtonEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingDragRelease(DataContext);

    private void PLadingDragHandle(object lSender, DragEventArgs lLadingEvent) =>
        PLadingTransferHandle(lLadingEvent, false);

    private void PLadingDropHandle(object lSender, DragEventArgs lLadingEvent) =>
        PLadingTransferHandle(lLadingEvent, true);

    private void PLadingTransferHandle(DragEventArgs lLadingEvent, bool lLadingDropFlag) =>
        QLadingEntrance.QLadingDropRun(
            DataContext,
            lLadingEvent.Data.GetData(DataFormats.FileDrop),
            lLadingEvent.AllowedEffects.ToString(),
            lLadingEvent.Handled,
            lLadingDropFlag,
            () => { lLadingEvent.Effects = DragDropEffects.Copy; lLadingEvent.Handled = true; },
            () => { lLadingEvent.Effects = DragDropEffects.None; lLadingEvent.Handled = true; });
}

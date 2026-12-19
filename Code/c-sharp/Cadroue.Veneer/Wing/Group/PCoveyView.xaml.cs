using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PCoveyView : UserControl
{
    public PCoveyView() => InitializeComponent();

    private void PCoveyPressHandle(object lSender, MouseButtonEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyDragStart(
            DataContext,
            lCoveyEvent.GetPosition(PCoveyScrollView).X,
            lCoveyEvent.GetPosition(PCoveyScrollView).Y);

    private void PCoveyMoveHandle(object lSender, MouseEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyDragMove(
            DataContext,
            lCoveyEvent.GetPosition(PCoveyScrollView).X,
            lCoveyEvent.GetPosition(PCoveyScrollView).Y,
            lCoveyEvent.LeftButton.ToString(),
            lCoveyPayload => DragDrop.DoDragDrop(PCoveyScrollView, lCoveyPayload, DragDropEffects.Move));

    private void PCoveyReleaseHandle(object lSender, MouseButtonEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyDragRelease(DataContext);

    private void PCoveyDragHandle(object lSender, DragEventArgs lCoveyEvent) =>
        PCoveyTransferHandle(lCoveyEvent, false);

    private void PCoveyDropHandle(object lSender, DragEventArgs lCoveyEvent) =>
        PCoveyTransferHandle(lCoveyEvent, true);

    private void PCoveyTransferHandle(DragEventArgs lCoveyEvent, bool lCoveyDropFlag) =>
        QCoveyEntrance.QCoveyDropRun(
            DataContext,
            null,
            lCoveyEvent.Data.GetData(typeof(QCoveyTransfer)),
            lCoveyEvent.Data.GetData(typeof(QLadingTransfer)),
            lCoveyEvent.Data.GetData(DataFormats.FileDrop),
            lCoveyEvent.AllowedEffects.ToString(),
            lCoveyEvent.Handled,
            lCoveyDropFlag,
            () => { lCoveyEvent.Effects = DragDropEffects.Copy; lCoveyEvent.Handled = true; },
            () => { lCoveyEvent.Effects = DragDropEffects.Move; lCoveyEvent.Handled = true; },
            () => { lCoveyEvent.Effects = DragDropEffects.None; lCoveyEvent.Handled = true; });
}

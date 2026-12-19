using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PCoveyCardView : UserControl
{
    public PCoveyCardView() => InitializeComponent();

    private void PCoveyNameHandle(object lSender, MouseButtonEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyNameHandle(
            PCoveyCardFrame.Tag,
            DataContext,
            lCoveyEvent.ClickCount,
            () => { lCoveyEvent.Handled = true; });

    private void PCoveyFocusHandle(object lSender, DependencyPropertyChangedEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyFocusApply(
            PCoveyCardFrame.Tag,
            lCoveyEvent.NewValue,
            () =>
            {
                _ = PCoveyNameEditor.Focus();
                PCoveyNameEditor.SelectAll();
            },
            () => { _ = PCoveyNameFocus.Focus(); });

    private void PCoveyBlurHandle(object lSender, KeyboardFocusChangedEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyBlurHandle(PCoveyCardFrame.Tag, PCoveyNameEditor.IsKeyboardFocusWithin);

    private void PCoveyDragHandle(object lSender, DragEventArgs lCoveyEvent) =>
        PCoveyTransferHandle(lCoveyEvent, false);

    private void PCoveyDropHandle(object lSender, DragEventArgs lCoveyEvent) =>
        PCoveyTransferHandle(lCoveyEvent, true);

    private void PCoveyTransferHandle(DragEventArgs lCoveyEvent, bool lCoveyDropFlag) =>
        QCoveyEntrance.QCoveyDropRun(
            PCoveyCardFrame.Tag,
            DataContext,
            lCoveyEvent.Data.GetData(typeof(QCoveyTransfer)),
            lCoveyEvent.Data.GetData(typeof(QLadingTransfer)),
            lCoveyEvent.Data.GetData(DataFormats.FileDrop),
            lCoveyEvent.AllowedEffects.ToString(),
            lCoveyEvent.Handled,
            lCoveyDropFlag,
            lCoveyEvent.GetPosition(PCoveyRowList).Y,
            lCoveyIndex => PCoveyRowList.ItemContainerGenerator.ContainerFromIndex(lCoveyIndex) as UIElement,
            lCoveyItem => (
                lCoveyItem.TranslatePoint(new Point(0, 0), PCoveyRowList).Y,
                lCoveyItem.RenderSize.Height),
            () => { lCoveyEvent.Effects = DragDropEffects.Copy; lCoveyEvent.Handled = true; },
            () => { lCoveyEvent.Effects = DragDropEffects.Move; lCoveyEvent.Handled = true; },
            () => { lCoveyEvent.Effects = DragDropEffects.None; lCoveyEvent.Handled = true; });
}

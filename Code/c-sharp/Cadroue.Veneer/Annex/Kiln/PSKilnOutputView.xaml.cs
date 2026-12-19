using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Threading;
using Cadroue.Deportment.Kiln;

namespace Cadroue.Veneer;

public sealed partial class PSKilnOutputView : UserControl
{
    public PSKilnOutputView() => InitializeComponent();

    private void PSKilnLoadHandle(object lSender, RoutedEventArgs lKilnEvent) =>
        QKilnEntrance.QKilnCaretAttach(
            DataContext,
            () => _ = PSKilnNameBox.Focus(),
            lKilnScale => _ = Dispatcher.BeginInvoke(
                DispatcherPriority.Loaded,
                () => PSKilnNameView.ScrollToHorizontalOffset(lKilnScale(PSKilnNameView.ScrollableWidth))));

    private void PSKilnUnloadHandle(object lSender, RoutedEventArgs lKilnEvent) =>
        QKilnEntrance.QKilnCaretDetach(DataContext);

    private void PSKilnBoxHandle(object lSender, MouseButtonEventArgs lKilnEvent) =>
        QKilnEntrance.QKilnBoxHandle(
            DataContext,
            () => _ = PSKilnNameBox.Focus(),
            () => lKilnEvent.Handled = true);

    private void PSKilnKeyHandle(object lSender, KeyEventArgs lKilnEvent) =>
        QKilnEntrance.QKilnKeyHandle(
            DataContext,
            lKilnEvent.Key.ToString(),
            Keyboard.Modifiers.ToString(),
            () => lKilnEvent.Handled = true);

    private void PSKilnInputHandle(object lSender, TextCompositionEventArgs lKilnEvent) =>
        QKilnEntrance.QKilnInputHandle(
            DataContext,
            lKilnEvent.Text,
            () => lKilnEvent.Handled = true);
}

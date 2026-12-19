using System.Windows;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PSKeymapWindow : Window
{
    public PSKeymapWindow() => InitializeComponent();

    private void PSKeymapKeyHandle(object lSender, KeyEventArgs lKeymapEvent) =>
        QKeymapEntrance.QKeymapCaptureHandle(
            DataContext,
            lKeymapEvent.Key.ToString(),
            lKeymapEvent.SystemKey.ToString(),
            Keyboard.Modifiers.ToString(),
            () => { lKeymapEvent.Handled = true; });

    private void PSKeymapBlurHandle(object lSender, KeyboardFocusChangedEventArgs lKeymapEvent) =>
        QKeymapEntrance.QKeymapBlurHandle(DataContext);

    private void PSKeymapMinimizeHandle(object lSender, RoutedEventArgs lKeymapEvent) =>
        QCasementEntrance.QCasementMinimizeRun(PresentationSource.FromVisual(this));

    private void PSKeymapMaximizeHandle(object lSender, RoutedEventArgs lKeymapEvent) =>
        QCasementEntrance.QCasementMaximizeToggle(PresentationSource.FromVisual(this));
}

using System.Windows;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PSKilnWindow : Window
{
    public PSKilnWindow() => InitializeComponent();

    private void PSKilnMinimizeHandle(object lSender, RoutedEventArgs lKilnEvent) =>
        QCasementEntrance.QCasementMinimizeRun(PresentationSource.FromVisual(this));

    private void PSKilnMaximizeHandle(object lSender, RoutedEventArgs lKilnEvent) =>
        QCasementEntrance.QCasementMaximizeToggle(PresentationSource.FromVisual(this));
}

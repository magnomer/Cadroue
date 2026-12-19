using System.Windows;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PSTroupeWindow : Window
{
    public PSTroupeWindow() => InitializeComponent();

    private void PSTroupeMinimizeHandle(object lSender, RoutedEventArgs lTroupeEvent) =>
        QCasementEntrance.QCasementMinimizeRun(PresentationSource.FromVisual(this));

    private void PSTroupeMaximizeHandle(object lSender, RoutedEventArgs lTroupeEvent) =>
        QCasementEntrance.QCasementMaximizeToggle(PresentationSource.FromVisual(this));
}

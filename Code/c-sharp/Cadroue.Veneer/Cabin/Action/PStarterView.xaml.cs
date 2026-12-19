using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PStarterView : UserControl
{
    public PStarterView()
    {
        InitializeComponent();
        PStarterRelayTray.PlacementTarget = PStarterRelayButton;
    }

    private void PStarterTrayHandle(object? lSender, EventArgs lStarterEvent) =>
        QStarterEntrance.QStarterTrayOpen(DataContext, () => { _ = PStarterDetailList.Focus(); });

    private void PStarterKeyHandle(object lSender, KeyEventArgs lStarterEvent) =>
        QStarterEntrance.QStarterKeyHandle(
            DataContext,
            lStarterEvent.Key.ToString(),
            () => { lStarterEvent.Handled = true; });
}

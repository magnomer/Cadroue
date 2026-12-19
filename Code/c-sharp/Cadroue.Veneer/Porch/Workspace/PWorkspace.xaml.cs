using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PWorkspaceView : UserControl
{
    public PWorkspaceView() => InitializeComponent();

    private void PWorkspaceLoadHandle(object lSender, RoutedEventArgs lWorkspaceEvent) =>
        QDeckingEntrance.QDeckingHostAttach(
            DataContext,
            () => PDeckingPanelHost.ActualWidth,
            () => PDeckingPanelHost.ActualHeight,
            () => PDeckingPanelHost.MinHeight);

    private void PWorkspaceUnloadHandle(object lSender, RoutedEventArgs lWorkspaceEvent) =>
        QDeckingEntrance.QDeckingHostDetach(DataContext);

    private void PWorkspaceSizeHandle(object lSender, SizeChangedEventArgs lWorkspaceEvent) =>
        QDeckingEntrance.QDeckingScrollSync(DataContext);

    private void PWorkspaceLayoutHandle(object? lSender, EventArgs lWorkspaceEvent) =>
        QDeckingEntrance.QDeckingScrollSync(DataContext);
}

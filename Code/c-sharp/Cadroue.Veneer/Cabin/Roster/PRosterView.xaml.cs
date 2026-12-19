using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PRosterView : UserControl
{
    public PRosterView() => InitializeComponent();

    private void PRosterSizeHandle(object lSender, SizeChangedEventArgs lRosterEvent) =>
        QRosterEntrance.QRosterSizeHandle(DataContext, PRosterListColumn.ActualWidth, PRosterDetailColumn.ActualWidth,
            PRosterListColumn.MinWidth, PRosterDetailColumn.MinWidth,
            PRosterListColumn.Width.Value, PRosterDetailColumn.Width.Value);

    private void PRosterUnloadHandle(object lSender, RoutedEventArgs lRosterEvent) =>
        QRosterEntrance.QRosterPaneAttach(DataContext, null);

    private void PRosterLoadHandle(object lSender, RoutedEventArgs lRosterEvent) =>
        QRosterEntrance.QRosterPaneAttach(DataContext,
            (lRosterList, lRosterDetail) =>
            {
                PRosterListColumn.Width = new GridLength(lRosterList, GridUnitType.Star);
                PRosterDetailColumn.Width = new GridLength(lRosterDetail, GridUnitType.Star);
            });
}

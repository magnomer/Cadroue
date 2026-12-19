using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PSLogWindow : Window
{
    public PSLogWindow() => InitializeComponent();

    private void PSLogLoadHandle(object lSender, RoutedEventArgs lLogEvent) =>
        QLogEntrance.QLogScrollAttach(DataContext, PSLogFeedList.ScrollIntoView);

    private void PSLogUnloadHandle(object lSender, RoutedEventArgs lLogEvent) =>
        QLogEntrance.QLogScrollDetach(DataContext);

    private void PSLogScrollHandle(object lSender, ScrollChangedEventArgs lLogEvent) =>
        QLogEntrance.QLogScrollHandle(
            DataContext,
            lSender,
            lLogEvent.OriginalSource,
            lLogEvent.ExtentHeightChange,
            lLogEvent.ExtentHeight,
            lLogEvent.ViewportHeight,
            lLogEvent.VerticalOffset);
}

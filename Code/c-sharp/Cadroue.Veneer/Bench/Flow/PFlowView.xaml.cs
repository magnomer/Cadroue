using System.Windows;
using System.Windows.Automation.Peers;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Data;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PFlowView : UserControl
{
    public PFlowView() => InitializeComponent();

    private void PFlowDragHandle(object lSender, DragDeltaEventArgs lFlowEvent) =>
        QFlowEntrance.QFlowHeightAdjust(DataContext, new QFlowSizing(
            lFlowEvent.VerticalChange,
            PFlowBand.ActualHeight));

    private void PFlowKeyHandle(object lSender, KeyEventArgs lFlowEvent) =>
        QFlowEntrance.QFlowDividerHandle(
            DataContext,
            lFlowEvent.Key.ToString(),
            PFlowDivider.ActualHeight,
            PFlowBand.ActualHeight,
            () => { lFlowEvent.Handled = true; });

    private void PFlowNoticeHandle(object? lSender, DataTransferEventArgs lFlowEvent) =>
        QFlowEntrance.QFlowNoticeRun(
            DataContext,
            AutomationPeer.ListenerExists(AutomationEvents.LiveRegionChanged),
            () => UIElementAutomationPeer.CreatePeerForElement(PFlowNoticeLabel)
                .RaiseAutomationEvent(AutomationEvents.LiveRegionChanged));
}

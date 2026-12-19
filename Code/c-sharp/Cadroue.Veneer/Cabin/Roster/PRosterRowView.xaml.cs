using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PRosterRowView : UserControl
{
    public PRosterRowView() => InitializeComponent();

    private void PRosterContextHandle(object lSender, ContextMenuEventArgs lRosterEvent) =>
        QRosterEntrance.QRosterContextHandle(
            PRosterRowButton.Tag,
            DataContext,
            () => { lRosterEvent.Handled = true; });

    private void PRosterPressHandle(object lSender, MouseButtonEventArgs lRosterEvent) =>
        QRosterEntrance.QRosterPressHandle(
            PRosterRowButton.Tag,
            Keyboard.Modifiers.ToString(),
            () => _ = PRosterRowButton.Focus());
}

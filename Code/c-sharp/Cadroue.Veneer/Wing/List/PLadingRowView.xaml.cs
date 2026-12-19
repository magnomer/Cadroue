using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PLadingRowView : UserControl
{
    public PLadingRowView() => InitializeComponent();

    private void PLadingPressHandle(object lSender, MouseButtonEventArgs lLadingEvent) =>
        QLadingEntrance.QLadingDragStart(
            PLadingRowFrame.Tag,
            DataContext,
            Keyboard.Modifiers.ToString(),
            () => { lLadingEvent.Handled = true; });
}

using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PLadderRowView : UserControl
{
    public PLadderRowView() => InitializeComponent();

    private void PLadderDotHandle(object lSender, MouseButtonEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderDotHandle(
            PLadderRowFrame.Tag,
            DataContext,
            lLadderEvent.ClickCount,
            () => { lLadderEvent.Handled = true; });

    private void PLadderPressHandle(object lSender, MouseButtonEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderPressPrepare(
            PLadderRowFrame.Tag,
            DataContext,
            PLadderEditor.IsMouseOver,
            () => { _ = PLadderRowFocus.Focus(); });

    private void PLadderFocusHandle(object lSender, DependencyPropertyChangedEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderFocusApply(
            PLadderRowFrame.Tag,
            lLadderEvent.NewValue,
            () =>
            {
                _ = PLadderNameBox.Focus();
                PLadderNameBox.SelectAll();
            },
            () => { _ = PLadderRowFocus.Focus(); });

    private void PLadderBlurHandle(object lSender, KeyboardFocusChangedEventArgs lLadderEvent) =>
        QLadderEntrance.QLadderBlurHandle(PLadderRowFrame.Tag, PLadderEditor.IsKeyboardFocusWithin);
}

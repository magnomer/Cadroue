using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PPresetRowView : UserControl
{
    public PPresetRowView() => InitializeComponent();

    private void PPresetPressHandle(object lSender, MouseButtonEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetPressPrepare(
            PPresetRowFrame.Tag,
            DataContext,
            PPresetEditor.IsMouseOver,
            () => { _ = PPresetRowFocus.Focus(); });

    private void PPresetFocusHandle(object lSender, DependencyPropertyChangedEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetFocusApply(
            PPresetRowFrame.Tag,
            lPresetEvent.NewValue,
            () =>
            {
                _ = PPresetEditor.Focus();
                PPresetEditor.SelectAll();
            },
            () => { _ = PPresetRowFocus.Focus(); });

    private void PPresetBlurHandle(object lSender, KeyboardFocusChangedEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetBlurHandle(PPresetRowFrame.Tag);

    private void PPresetLoadHandle(object lSender, RoutedEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetFocusCheck(
            PPresetRowFrame.Tag,
            DataContext,
            () =>
            {
                _ = PPresetRowFocus.Focus();
                PPresetRowFocus.BringIntoView();
            });
}

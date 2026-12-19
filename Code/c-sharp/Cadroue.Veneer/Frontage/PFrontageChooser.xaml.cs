using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PFrontageChooser : ComboBox
{
    public PFrontageChooser() => InitializeComponent();

    private void PFrontageDropAdd(object? lSender, EventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageDropAdd(Tag, this);

    private void PFrontageDropRemove(object? lSender, EventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageDropRemove(Tag, this);

    private void PFrontageInputAdd(object lSender, KeyboardFocusChangedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageEditableAdd(Tag, this, IsEditable);

    private void PFrontageInputRemove(object lSender, KeyboardFocusChangedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageInputRemove(Tag, this);

    private void PFrontageUnloadHandle(object lSender, RoutedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageInputClear(Tag, this);
}

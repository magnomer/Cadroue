using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PMonocleCropView : UserControl
{
    public PMonocleCropView() => InitializeComponent();

    private void PMonocleFocusHandle(object lSender, DependencyPropertyChangedEventArgs lMonocleEvent) =>
        QMonocleEntrance.QMonocleFocusSet(DataContext, lMonocleEvent.NewValue);
}

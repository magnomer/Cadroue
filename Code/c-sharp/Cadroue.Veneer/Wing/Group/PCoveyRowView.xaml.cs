using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PCoveyRowView : UserControl
{
    public PCoveyRowView() => InitializeComponent();

    private void PCoveyPressHandle(object lSender, MouseButtonEventArgs lCoveyEvent) =>
        QCoveyEntrance.QCoveyPressPrepare(PCoveyRowFrame.Tag, DataContext);
}

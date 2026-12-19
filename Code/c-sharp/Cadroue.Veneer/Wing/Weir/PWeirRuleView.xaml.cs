using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PWeirRuleView : UserControl
{
    public PWeirRuleView() => InitializeComponent();

    private void PWeirSelectHandle(object lSender, MouseButtonEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirRuleSelect(PWeirRuleFrame.Tag, DataContext);

    private void PWeirFocusHandle(object lSender, KeyboardFocusChangedEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirRuleSelect(PWeirRuleFrame.Tag, DataContext);

    private void PWeirPressHandle(object lSender, MouseButtonEventArgs lWeirEvent) =>
        QWeirEntrance.QWeirDragPrepare(
            PWeirRuleFrame.Tag,
            DataContext,
            lWeirEvent.GetPosition(PWeirRuleFrame).X,
            lWeirEvent.GetPosition(PWeirRuleFrame).Y);
}

using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PVitrineView : UserControl
{
    public PVitrineView() => InitializeComponent();

    private void PVitrineOverlayHandle(object? lSender, EventArgs lVitrineEvent) =>
        QVitrineEntrance.QVitrineOverlayApply(DataContext, new QVitrineSurface(
            PresentationSource.FromVisual(PVitrineOverlayPane.Child),
            PVitrineStageSlot.ActualWidth,
            PVitrineStageSlot.ActualHeight));
}

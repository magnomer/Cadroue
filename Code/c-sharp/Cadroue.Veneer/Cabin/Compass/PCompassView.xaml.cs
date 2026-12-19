using System.Windows;
using System.Windows.Controls;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PCompassView : UserControl
{
    public PCompassView() => InitializeComponent();

    private void PCompassSizeHandle(object? lSender, EventArgs lCompassEvent) =>
        PCompassDividerSend();

    private void PCompassDividerSend() =>
        QCompassEntrance.QCompassDividerUpdate(
            DataContext,
            [
                (PCompassZoomGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassZoomGroup.IsVisible),
                (PCompassPlayGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassPlayGroup.IsVisible),
                (PCompassSectionGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassSectionGroup.IsVisible),
                (PCompassRangeGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassRangeGroup.IsVisible),
                (PCompassAnchorGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassAnchorGroup.IsVisible),
                (PCompassVolumeGroup.TranslatePoint(new Point(0, 0), PCompassLinePanel).Y,
                    PCompassVolumeGroup.IsVisible),
            ]);
}

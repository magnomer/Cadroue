using System.Windows.Controls;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PPresetView : UserControl
{
    public PPresetView() => InitializeComponent();

    private void PPresetPressHandle(object lSender, MouseButtonEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetRowHandle(
            DataContext,
            lPresetEvent.ClickCount,
            lPresetEvent.GetPosition(PPresetCardList).X,
            lPresetEvent.GetPosition(PPresetCardList).Y,
            () => { lPresetEvent.Handled = true; },
            PPresetCardList.CaptureMouse,
            PPresetCardList.ReleaseMouseCapture);

    private void PPresetPanelHandle(object lSender, MouseButtonEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetPanelHandle(DataContext);

    private void PPresetMoveHandle(object lSender, MouseEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetDragMove(
            DataContext,
            lPresetEvent.GetPosition(PPresetCardList).X,
            lPresetEvent.GetPosition(PPresetCardList).Y,
            lPresetEvent.LeftButton.ToString(),
            PPresetCardList.ActualHeight);

    private void PPresetReleaseHandle(object lSender, MouseButtonEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetDragRelease(
            DataContext,
            lPresetEvent.GetPosition(PPresetCardList).Y,
            PPresetCardList.ActualHeight);

    private void PPresetCaptureHandle(object lSender, MouseEventArgs lPresetEvent) =>
        QPresetEntrance.QPresetDragCancel(DataContext);
}

using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QRosetteEntrance : ObservableObject
{
    private const int QRosetteSide = 120;
    private const double QRosetteDot = 11.0;

    private QRosetteSpot? _qRosetteSpot;
    private double _qRosetteBrightness = QRosetteGeometry.QRosetteGeometryOrigin;
    private bool _qRosetteOpenFlag, _qRosetteCaptureFlag;

    [ObservableProperty] private string _qRosetteWheelCaption = string.Empty;
    [ObservableProperty] private string _qRosetteBrightnessCaption = string.Empty;
    [ObservableProperty] private bool _qRosetteDotPresence;
    [ObservableProperty] private double _qRosetteDotAbscissa;
    [ObservableProperty] private double _qRosetteDotOrdinate;
    [ObservableProperty] private byte[]? _qRosetteWheelImage;

    private QRosetteEntrance()
    {
    }

    public event Action<QRosettePoint>? QRosetteEntrancePress;
    public event Action<double>? QRosetteBrightnessAlteration;

    public double QRosetteBrightness
    {
        get => _qRosetteBrightness;
        set
        {
            if (!SetProperty(ref _qRosetteBrightness, value)) { return; }
            QRosetteWheelDraw(value);
            QRosetteBrightnessAlteration?.Invoke(value);
        }
    }

    public static QRosetteEntrance QRosetteEntranceCreate() => new();

    public uint? QRosetteEntranceResolve(QRosettePoint lRosettePoint) =>
        QRosetteWheel.QRosetteWheelResolve(lRosettePoint);

    public QRosetteSpot QRosetteEntrancePlace(
        byte lRosetteRedChannel, byte lRosetteGreenChannel, byte lRosetteBlueChannel) =>
        QRosetteWheel.QRosetteWheelPlace(lRosetteRedChannel, lRosetteGreenChannel, lRosetteBlueChannel);

    public (double, double) QRosetteColorRead(QRosettePoint lRosettePoint) =>
        QRosetteWheel.QRosetteHueRead(lRosettePoint);

    public QRosetteSpot QRosetteEntrancePlace(double lRosetteHue, double lRosetteSaturation) =>
        QRosetteWheel.QRosetteWheelPlace(lRosetteHue, lRosetteSaturation);

    public void QRosetteEntranceOpen(QRosetteCaption lRosetteCaption)
    {
        if (_qRosetteOpenFlag) { return; }
        _qRosetteOpenFlag = true;
        QRosetteWheelCaption = lRosetteCaption.QRosetteWheelCaption;
        QRosetteBrightnessCaption = lRosetteCaption.QRosetteBrightnessCaption;
        _qRosetteBrightness = QRosetteGeometry.QRosetteGeometryOrigin;
        OnPropertyChanged(nameof(QRosetteBrightness));
        QRosetteWheelDraw(_qRosetteBrightness);
        QRosetteEntranceShow(_qRosetteSpot);
    }

    public void QRosetteBrightnessSet(double lRosetteBrightness)
    {
        double lRosetteLevel = double.IsFinite(lRosetteBrightness) ? Math.Clamp(lRosetteBrightness, 0, 1) : 0;
        if (SetProperty(ref _qRosetteBrightness, lRosetteLevel, nameof(QRosetteBrightness)))
            QRosetteWheelDraw(lRosetteLevel);
    }

    public void QRosetteEntranceShow(QRosetteSpot? lRosetteSpot)
    {
        _qRosetteSpot = lRosetteSpot;
        if (lRosetteSpot is null
            || QRosetteGeometry.QRosetteGeometryPlace(lRosetteSpot, QRosetteSide, QRosetteDot)
                is not { } lRosettePoint)
        {
            QRosetteDotPresence = false;
            return;
        }

        QRosetteDotAbscissa = lRosettePoint.QRosettePointAbscissa;
        QRosetteDotOrdinate = lRosettePoint.QRosettePointOrdinate;
        QRosetteDotPresence = true;
    }

    public static void QRosetteDragStart(
        object? lRosetteContext, double lRosetteAbscissa, double lRosetteOrdinate, Func<bool> lRosetteCapture)
    {
        if (lRosetteContext is not QRosetteEntrance lRosetteTarget || !lRosetteCapture()) { return; }
        lRosetteTarget._qRosetteCaptureFlag = true;
        lRosetteTarget.QRosetteSpotMove(lRosetteAbscissa, lRosetteOrdinate);
    }

    public static void QRosetteDragMove(
        object? lRosetteContext, double lRosetteAbscissa, double lRosetteOrdinate, string lRosetteButtonState)
    {
        if (lRosetteContext is not QRosetteEntrance lRosetteTarget || !lRosetteTarget._qRosetteCaptureFlag
            || !string.Equals(lRosetteButtonState, "Pressed", StringComparison.Ordinal))
        { return; }
        lRosetteTarget.QRosetteSpotMove(lRosetteAbscissa, lRosetteOrdinate);
    }

    public static void QRosetteDragFinish(
        object? lRosetteContext, double lRosetteAbscissa, double lRosetteOrdinate, Action lRosetteReleaseAction)
    {
        if (lRosetteContext is not QRosetteEntrance lRosetteTarget || !lRosetteTarget._qRosetteCaptureFlag)
        { return; }
        lRosetteTarget._qRosetteCaptureFlag = false;
        lRosetteReleaseAction();
        if (QRosetteGeometry.QRosetteGeometryResolve(lRosetteAbscissa, lRosetteOrdinate, QRosetteSide)
            is { } lRosettePoint)
        {
            lRosetteTarget.QRosetteEntrancePress?.Invoke(
                lRosettePoint with { QRosettePointBrightness = lRosetteTarget._qRosetteBrightness });
        }
    }

    public static void QRosetteDragCancel(object? lRosetteContext)
    {
        if (lRosetteContext is QRosetteEntrance lRosetteTarget) { lRosetteTarget._qRosetteCaptureFlag = false; }
    }

    public void QRosetteEntranceClose()
    {
        _qRosetteOpenFlag = false;
        _qRosetteCaptureFlag = false;
        _qRosetteSpot = null;
        QRosetteDotPresence = false;
    }

    private void QRosetteSpotMove(double lRosetteAbscissa, double lRosetteOrdinate)
    {
        if (QRosetteGeometry.QRosetteGeometryResolve(lRosetteAbscissa, lRosetteOrdinate, QRosetteSide)
            is { } lRosettePoint)
            QRosetteEntranceShow(new QRosetteSpot(
                lRosettePoint.QRosettePointAbscissa, lRosettePoint.QRosettePointOrdinate));
    }

    private void QRosetteWheelDraw(double lRosetteBrightness)
    {
        if (QRosetteWheel.QRosetteWheelDraw(QRosetteSide, lRosetteBrightness) is { } lRosetteBitmap)
            QRosetteWheelImage = lRosetteBitmap;
    }
}

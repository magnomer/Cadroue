namespace Cadroue.Deportment;

public sealed record QRosetteCaption(string QRosetteWheelCaption, string QRosetteBrightnessCaption);

public sealed record QRosettePoint(double QRosettePointAbscissa, double QRosettePointOrdinate)
{
    public double QRosettePointBrightness { get; init; } = QRosetteGeometry.QRosetteGeometryOrigin;
}

public sealed record QRosetteSpot(double QRosetteSpotAbscissa, double QRosetteSpotOrdinate);

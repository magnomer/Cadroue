namespace Cadroue.Deportment;

internal static class QRosetteGeometry
{
    internal const double QRosetteGeometryOrigin = 0.9;

    private const double QRosetteGeometryRatio = 0.45;

    internal static QRosettePoint? QRosetteGeometryResolve(
        double lRosetteAbscissa, double lRosetteOrdinate, int lRosetteSide)
    {
        double lRosetteRadius = lRosetteSide * QRosetteGeometryRatio;
        if (lRosetteRadius <= 0 || !double.IsFinite(lRosetteAbscissa) || !double.IsFinite(lRosetteOrdinate))
        {
            return null;
        }

        double lRosetteCentre = lRosetteSide * 0.5;
        double lRosetteScale = Math.Pow(lRosetteRadius, -1);
        double lRosetteAbscissaOffset = (lRosetteAbscissa - lRosetteCentre) * lRosetteScale;
        double lRosetteOrdinateOffset = (lRosetteOrdinate - lRosetteCentre) * lRosetteScale;
        double lRosetteRadialDistance = Math.Sqrt(
            lRosetteAbscissaOffset * lRosetteAbscissaOffset + lRosetteOrdinateOffset * lRosetteOrdinateOffset);
        if (!double.IsFinite(lRosetteRadialDistance))
        {
            return null;
        }

        if (lRosetteRadialDistance > 1)
        {
            double lRosetteFactor = Math.Pow(lRosetteRadialDistance, -1);
            lRosetteAbscissaOffset *= lRosetteFactor;
            lRosetteOrdinateOffset *= lRosetteFactor;
        }

        return new QRosettePoint((lRosetteAbscissaOffset + 1) / 2, (lRosetteOrdinateOffset + 1) / 2);
    }

    internal static QRosettePoint? QRosetteGeometryPlace(
        QRosetteSpot lRosetteSpot, int lRosetteSide, double lRosetteMarkerWidth)
    {
        if (lRosetteSide < 1)
        {
            return null;
        }

        double lRosetteFiniteDiameter = double.IsFinite(lRosetteMarkerWidth) ? lRosetteMarkerWidth : 0;
        double lRosetteCentre = lRosetteSide / 2.0;
        double lRosetteRadius = lRosetteSide * QRosetteGeometryRatio;
        return new QRosettePoint(
            lRosetteCentre + (2 * lRosetteSpot.QRosetteSpotAbscissa - 1) * lRosetteRadius - lRosetteFiniteDiameter / 2,
            lRosetteCentre + (2 * lRosetteSpot.QRosetteSpotOrdinate - 1) * lRosetteRadius - lRosetteFiniteDiameter / 2);
    }
}

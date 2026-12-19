using System.Buffers.Binary;

namespace Cadroue.Deportment;

internal static class QRosetteWheel
{
    private const int QRosetteHeaderLength = 122;
    private const int QRosetteInfoLength = 108;
    internal static uint? QRosetteWheelResolve(QRosettePoint lRosettePoint)
    {
        (double lRosetteHue, double lRosetteSaturation) = QRosetteHueRead(lRosettePoint);
        return QRosetteWheelConvert(lRosetteHue, lRosetteSaturation, lRosettePoint.QRosettePointBrightness)
            is (byte lRosetteRedChannel, byte lRosetteGreenChannel, byte lRosetteBlueChannel)
            ? lRosetteRedChannel | ((uint)lRosetteGreenChannel << 8) | ((uint)lRosetteBlueChannel << 16)
            : null;
    }

    internal static (double, double) QRosetteHueRead(QRosettePoint lRosettePoint)
    {
        double lRosetteAbscissa = lRosettePoint.QRosettePointAbscissa * 2 - 1;
        double lRosetteOrdinate = 1 - lRosettePoint.QRosettePointOrdinate * 2;
        double lRosetteHue = (double.RadiansToDegrees(Math.Atan2(lRosetteOrdinate, lRosetteAbscissa)) + 360) % 360;
        double lRosetteSaturation = Math.Clamp(
            Math.Sqrt(lRosetteAbscissa * lRosetteAbscissa + lRosetteOrdinate * lRosetteOrdinate), 0, 1);
        return (lRosetteHue, lRosetteSaturation);
    }

    internal static QRosetteSpot QRosetteWheelPlace(double lRosetteHue, double lRosetteSaturation)
    {
        double lRosetteAngle = double.DegreesToRadians(lRosetteHue);
        double lRosetteRadius = lRosetteSaturation * 0.5;
        return new(0.5 + lRosetteRadius * Math.Cos(lRosetteAngle), 0.5 - lRosetteRadius * Math.Sin(lRosetteAngle));
    }

    internal static QRosetteSpot QRosetteWheelPlace(
        byte lRosetteRedChannel, byte lRosetteGreenChannel, byte lRosetteBlueChannel)
    {
        int lRosetteMaximum = Math.Max(lRosetteRedChannel, Math.Max(lRosetteGreenChannel, lRosetteBlueChannel));
        int lRosetteMinimum = Math.Min(lRosetteRedChannel, Math.Min(lRosetteGreenChannel, lRosetteBlueChannel));
        int lRosetteChroma = lRosetteMaximum - lRosetteMinimum;
        if (lRosetteChroma == 0)
        {
            return new(0.5, 0.5);
        }

        double lRosetteSector = lRosetteMaximum == lRosetteRedChannel
            ? (lRosetteGreenChannel - lRosetteBlueChannel) / (double)lRosetteChroma
            : lRosetteMaximum == lRosetteGreenChannel
                ? (lRosetteBlueChannel - lRosetteRedChannel) / (double)lRosetteChroma + 2
                : (lRosetteRedChannel - lRosetteGreenChannel) / (double)lRosetteChroma + 4;
        return QRosetteWheelPlace(lRosetteSector * 60, lRosetteChroma / (double)lRosetteMaximum);
    }

    internal static byte[]? QRosetteWheelDraw(int lRosetteSide, double lRosetteBrightness)
    {
        double lRosetteRadius = lRosetteSide * 0.45;
        int lRosetteRowStride = lRosetteSide * 4;
        int lRosettePixelCount = lRosetteSide * lRosetteRowStride;
        if (lRosetteRadius <= 0 || lRosettePixelCount <= 0)
        {
            return null;
        }

        byte[] lRosetteBitmap = new byte[QRosetteHeaderLength + lRosettePixelCount];
        _ = BinaryPrimitives.TryWriteUInt16LittleEndian(lRosetteBitmap.AsSpan(0), 0x4D42);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(2), lRosetteBitmap.Length);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(10), QRosetteHeaderLength);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(14), QRosetteInfoLength);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(18), lRosetteSide);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(22), -lRosetteSide);
        _ = BinaryPrimitives.TryWriteInt16LittleEndian(lRosetteBitmap.AsSpan(26), 1);
        _ = BinaryPrimitives.TryWriteInt16LittleEndian(lRosetteBitmap.AsSpan(28), 32);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(30), 3);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(34), lRosettePixelCount);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(38), 3780);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(42), 3780);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(54), 0x00FF0000);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(58), 0x0000FF00);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(62), 0x000000FF);
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(66), unchecked((int)0xFF000000));
        _ = BinaryPrimitives.TryWriteInt32LittleEndian(lRosetteBitmap.AsSpan(70), 0x73524742);

        double lRosetteCentre = lRosetteSide * 0.5;
        double lRosetteScale = Math.Pow(lRosetteRadius, -1);
        double lRosetteClampedBrightness =
            double.IsNaN(lRosetteBrightness) ? 0 : Math.Clamp(lRosetteBrightness, 0, 1);
        for (int lRosettePixelRow = 0; lRosettePixelRow < lRosetteSide; lRosettePixelRow++)
        {
            double lRosetteOrdinateOffset = (lRosetteCentre - (lRosettePixelRow + 0.5)) * lRosetteScale;
            for (int lRosettePixelColumn = 0; lRosettePixelColumn < lRosetteSide; lRosettePixelColumn++)
            {
                double lRosetteAbscissaOffset =
                    (lRosettePixelColumn + 0.5 - lRosetteCentre) * lRosetteScale;
                double lRosetteRadialDistance = Math.Sqrt(
                    lRosetteAbscissaOffset * lRosetteAbscissaOffset
                    + lRosetteOrdinateOffset * lRosetteOrdinateOffset);
                if (lRosetteRadialDistance > 1)
                {
                    continue;
                }

                double lRosetteHue = Math.Atan2(lRosetteOrdinateOffset, lRosetteAbscissaOffset) * 180.0 / Math.PI;
                if (lRosetteHue < 0)
                {
                    lRosetteHue += 360;
                }

                double lRosetteOpacity = Math.Round(
                    Math.Clamp((1 - lRosetteRadialDistance) * lRosetteRadius, 0, 1) * 255);
                if (!(lRosetteOpacity is >= byte.MinValue and <= byte.MaxValue)
                    || QRosetteWheelConvert(lRosetteHue, lRosetteRadialDistance, lRosetteClampedBrightness)
                        is not (byte lRosetteRedChannel, byte lRosetteGreenChannel, byte lRosetteBlueChannel))
                {
                    return null;
                }

                byte lRosetteAlphaChannel = checked((byte)lRosetteOpacity);
                int lRosettePackedPixel =
                    lRosetteBlueChannel | (lRosetteGreenChannel << 8)
                    | (lRosetteRedChannel << 16) | (lRosetteAlphaChannel << 24);
                _ = BinaryPrimitives.TryWriteInt32LittleEndian(
                    lRosetteBitmap.AsSpan(
                        QRosetteHeaderLength + lRosettePixelRow * lRosetteRowStride + lRosettePixelColumn * 4),
                    lRosettePackedPixel);
            }
        }

        return lRosetteBitmap;
    }

    private static (byte, byte, byte)? QRosetteWheelConvert(
        double lRosetteHue, double lRosetteSaturation, double lRosetteBrightness)
    {
        double lRosetteChroma = lRosetteBrightness * lRosetteSaturation;
        double lRosetteSector = lRosetteHue / 60;
        double lRosetteIntermediateChroma = lRosetteChroma * (1 - Math.Abs(lRosetteSector % 2 - 1));
        double lRosetteChannelBase = lRosetteBrightness - lRosetteChroma;
        (double lRosetteRedChannel, double lRosetteGreenChannel, double lRosetteBlueChannel) = lRosetteSector switch
        {
            < 1 => (lRosetteChroma, lRosetteIntermediateChroma, 0.0),
            < 2 => (lRosetteIntermediateChroma, lRosetteChroma, 0.0),
            < 3 => (0.0, lRosetteChroma, lRosetteIntermediateChroma),
            < 4 => (0.0, lRosetteIntermediateChroma, lRosetteChroma),
            < 5 => (lRosetteIntermediateChroma, 0.0, lRosetteChroma),
            _ => (lRosetteChroma, 0.0, lRosetteIntermediateChroma),
        };
        lRosetteRedChannel = Math.Clamp(Math.Round((lRosetteRedChannel + lRosetteChannelBase) * 255.0), 0.0, 255.0);
        lRosetteGreenChannel =
            Math.Clamp(Math.Round((lRosetteGreenChannel + lRosetteChannelBase) * 255.0), 0.0, 255.0);
        lRosetteBlueChannel = Math.Clamp(Math.Round((lRosetteBlueChannel + lRosetteChannelBase) * 255.0), 0.0, 255.0);
        if (!(lRosetteRedChannel is >= byte.MinValue and <= byte.MaxValue
            && lRosetteGreenChannel is >= byte.MinValue and <= byte.MaxValue
            && lRosetteBlueChannel is >= byte.MinValue and <= byte.MaxValue))
        {
            return null;
        }

        return (checked((byte)lRosetteRedChannel), checked((byte)lRosetteGreenChannel),
            checked((byte)lRosetteBlueChannel));
    }
}

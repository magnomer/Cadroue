namespace Cadroue.Capsule;

internal static class LTimecodeSpan
{
    internal static LTimecodePlacement LTimecodeSpanMeasure(LTimecodeSurface lTimecodeSurface)
    {
        double lTimecodeWidth = lTimecodeSurface.LTimecodeSurfaceWidth;
        if (!double.IsFinite(lTimecodeWidth) || lTimecodeWidth <= 0)
        {
            return new LTimecodePlacementFault(LTimecodeFault.LTimecodeFaultWidth);
        }

        double lTimecodeFraction =
            lTimecodeSurface.LTimecodeSurfaceOffset / (double)lTimecodeWidth;
        if (!double.IsFinite(lTimecodeFraction))
        {
            return new LTimecodePlacementFault(LTimecodeFault.LTimecodeFaultFraction);
        }

        return new LTimecodePlacementRatio(Math.Clamp(lTimecodeFraction, 0d, 1d));
    }
}

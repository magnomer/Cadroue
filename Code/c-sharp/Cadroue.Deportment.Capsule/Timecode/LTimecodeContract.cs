namespace Cadroue.Capsule;

public enum LTimecodeFault
{
    LTimecodeFaultWidth,
    LTimecodeFaultFraction,
}

public sealed record LTimecodeSurface(
    double LTimecodeSurfaceOffset,
    double LTimecodeSurfaceWidth);

public abstract record LTimecodePlacement;

public sealed record LTimecodePlacementRatio(double LTimecodeRatio) : LTimecodePlacement;

public sealed record LTimecodePlacementFault(LTimecodeFault LTimecodeFault) : LTimecodePlacement;

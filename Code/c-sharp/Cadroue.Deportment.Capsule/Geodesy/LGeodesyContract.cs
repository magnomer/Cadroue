namespace Cadroue.Capsule;

public sealed record LGeodesyBounds(
    double LGeodesyBoundsAbscissa,
    double LGeodesyBoundsOrdinate,
    double LGeodesyBoundsWidth,
    double LGeodesyBoundsHeight);

public sealed record LGeodesyTarget(
    double LGeodesyTargetWidth,
    double LGeodesyTargetHeight,
    double? LGeodesyTargetAbscissa,
    double? LGeodesyTargetOrdinate);

internal sealed record LGeodesyScale(
    double LGeodesyScaleAbscissa,
    double LGeodesyScaleOrdinate);

internal sealed record LGeodesyArea(
    int LGeodesyAreaAbscissa,
    int LGeodesyAreaOrdinate,
    int LGeodesyAreaWidth,
    int LGeodesyAreaHeight);

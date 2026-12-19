namespace Cadroue.Deportment;

public enum QRoundsmanState : byte
{
    QRoundsmanStateProbe = 0,
    QRoundsmanStateReadiness = 1,
    QRoundsmanStateAbsence = 2,
}

public readonly record struct QRoundsmanBadge(
    QRoundsmanState QRoundsmanBadgeKind,
    string QRoundsmanBadgeLabel);

public readonly record struct QRoundsmanRow(
    string QRoundsmanFeatureLabel,
    string QRoundsmanFilterLabel,
    QRoundsmanBadge QRoundsmanFeatureBadge);

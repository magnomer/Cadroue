namespace Cadroue.Deportment;

public sealed record QFrontagePart(
    QSigilEntrance QFrontageSigil,
    QGantryEntrance QFrontageGantry,
    QDeckingEntrance QFrontageDais,
    QBinnacleEntrance QFrontageBinnacle,
    QKeymapEntrance QFrontageChord);

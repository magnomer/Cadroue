namespace Cadroue.Capsule;

internal static class LCellarGuard
{
    internal static bool LCellarGuardCheck(LCellarEntry? lCellarEntry) => lCellarEntry switch
    {
        LCellarPlacement lCellarPlacement => Enum.IsDefined(lCellarPlacement.LCellarPlacementTarget)
            && LCellarGuardCheck(lCellarPlacement.LCellarPlacementAbscissa)
            && LCellarGuardCheck(lCellarPlacement.LCellarPlacementOrdinate)
            && LCellarGuardConfirm(lCellarPlacement.LCellarPlacementWidth)
            && LCellarGuardConfirm(lCellarPlacement.LCellarPlacementHeight),
        LCellarFlow lCellarFlow => LCellarGuardConfirm(lCellarFlow.LCellarLayoutHeight),
        LCellarFloat lCellarFloat => Enum.IsDefined(lCellarFloat.LCellarFloatOverlay),
        LCellarShelf lCellarShelf => !string.IsNullOrEmpty(lCellarShelf.LCellarGroupKey),
        LCellarCompletion => true,
        LCellarPane lCellarPane => !string.IsNullOrEmpty(lCellarPane.LCellarPaneScene)
            && lCellarPane.LCellarPaneTab >= 0
            && lCellarPane.LCellarPanePanel >= 0
            && double.IsFinite(lCellarPane.LCellarPaneWidth) && lCellarPane.LCellarPaneWidth >= 0,
        _ => false,
    };

    private static bool LCellarGuardCheck(double? lCellarPosition) =>
        lCellarPosition is null || double.IsFinite(lCellarPosition.GetValueOrDefault());

    private static bool LCellarGuardConfirm(double lCellarSize) =>
        double.IsFinite(lCellarSize) && lCellarSize > 0;
}

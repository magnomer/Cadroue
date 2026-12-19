using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QKeymapRouter
{
    private readonly QKeymapActionMap _qKeymapActionMap;
    private readonly Dictionary<string, LConcordanceCommand> _qKeymapGestureMap = new(StringComparer.OrdinalIgnoreCase);

    private QKeymapRouter(QKeymapActionMap qKeymapActionMap) => _qKeymapActionMap = qKeymapActionMap;

    public static QKeymapRouter QKeymapRouterCreate(
        QKeymapActionMap qKeymapActionMap,
        LConcordanceBinding[] lKeymapList)
    {
        QKeymapRouter qKeymapRouter = new(qKeymapActionMap);
        qKeymapRouter.QKeymapRouterSync(lKeymapList);
        return qKeymapRouter;
    }

    public void QKeymapRouterSync(LConcordanceBinding[] lKeymapList)
    {
        _qKeymapGestureMap.Clear();
        foreach (LConcordanceBinding lKeymapEntry in lKeymapList)
        {
            if (lKeymapEntry.LConcordanceGesture.Length > 0)
            {
                _ = _qKeymapGestureMap.TryAdd(lKeymapEntry.LConcordanceGesture, lKeymapEntry.LConcordanceCommand);
            }
        }
    }

    public bool QKeymapRouterHandle(string qKeymapGesture) =>
        _qKeymapGestureMap.TryGetValue(qKeymapGesture, out LConcordanceCommand lKeymapCommand)
        && QKeymapRouterDispatch(lKeymapCommand);

    public bool QKeymapRouterDispatch(LConcordanceCommand lKeymapCommand) => lKeymapCommand switch
    {
        LConcordanceCommand.LConcordanceGuideAction => _qKeymapActionMap.QKeymapGuideAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceToggleAction => _qKeymapActionMap.QKeymapToggleAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceClearanceAction => _qKeymapActionMap.QKeymapClearanceAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceReversalAction => _qKeymapActionMap.QKeymapReversalAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceRestorationAction =>
            _qKeymapActionMap.QKeymapRestorationAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceReleaseAction => _qKeymapActionMap.QKeymapReleaseAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceEnlargementAction =>
            _qKeymapActionMap.QKeymapEnlargementAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceReductionAction => _qKeymapActionMap.QKeymapReductionAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordancePreviousAction => _qKeymapActionMap.QKeymapPreviousAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceNearestAction => _qKeymapActionMap.QKeymapNearestAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceNextAction => _qKeymapActionMap.QKeymapNextAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceAdditionAction => _qKeymapActionMap.QKeymapAdditionAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceOriginAction => _qKeymapActionMap.QKeymapOriginAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceDivisionAction => _qKeymapActionMap.QKeymapDivisionAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceEndAction => _qKeymapActionMap.QKeymapEndAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceDeletionAction => _qKeymapActionMap.QKeymapDeletionAction?.Invoke() ?? false,
        LConcordanceCommand.LConcordanceTitleAction => _qKeymapActionMap.QKeymapTitleAction?.Invoke() ?? false,
        _ => false,
    };
}

using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed record QKeymapActionMap(
    Func<bool>? QKeymapGuideAction = null,
    Func<bool>? QKeymapToggleAction = null,
    Func<bool>? QKeymapClearanceAction = null,
    Func<bool>? QKeymapReversalAction = null,
    Func<bool>? QKeymapRestorationAction = null,
    Func<bool>? QKeymapReleaseAction = null,
    Func<bool>? QKeymapEnlargementAction = null,
    Func<bool>? QKeymapReductionAction = null,
    Func<bool>? QKeymapPreviousAction = null,
    Func<bool>? QKeymapNearestAction = null,
    Func<bool>? QKeymapNextAction = null,
    Func<bool>? QKeymapAdditionAction = null,
    Func<bool>? QKeymapOriginAction = null,
    Func<bool>? QKeymapDivisionAction = null,
    Func<bool>? QKeymapEndAction = null,
    Func<bool>? QKeymapDeletionAction = null,
    Func<bool>? QKeymapTitleAction = null);

public sealed partial class QKeymapRow : ObservableObject
{
    [ObservableProperty] private string _qKeymapRowCaption;

    public QKeymapRow(
        LConcordanceCommand qKeymapRowAction,
        string qKeymapRowLabel,
        string qKeymapRowGesture,
        string qKeymapRowCaption)
    {
        QKeymapRowAction = qKeymapRowAction;
        QKeymapRowLabel = qKeymapRowLabel;
        QKeymapRowGesture = qKeymapRowGesture;
        _qKeymapRowCaption = qKeymapRowCaption;
    }

    public LConcordanceCommand QKeymapRowAction { get; }
    public string QKeymapRowLabel { get; }
    public string QKeymapRowGesture { get; set; }
    public string QKeymapRowCandidate { get; set; } = string.Empty;
}

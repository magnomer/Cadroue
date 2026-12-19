using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QGantryTab : ObservableObject
{
    [ObservableProperty] private Guid _qGantryTabId;
    [ObservableProperty] private string _qGantryTabCaption = string.Empty;
    public string QGantryTabName { get; set; } = string.Empty;
    [ObservableProperty] private string _qGantryTabIcon = string.Empty;
    [ObservableProperty] private bool _qGantryTabSelection;
    [ObservableProperty] private string _qGantryTabStatus = string.Empty;
    [ObservableProperty] private string _qGantryTabRemoval = string.Empty;
    [ObservableProperty] private bool _qGantryTabHighlight;
    [ObservableProperty] private bool _qGantryTabDivider;
    [ObservableProperty] private bool _qGantryTabEditing;
    [ObservableProperty] private string _qGantryTabDraft = string.Empty;
    [ObservableProperty] private double _qGantryTabFade = 1.0;
}

public readonly record struct QGantryOption(
    LQuireKind QGantryOptionKind,
    string QGantryOptionLabel,
    string QGantryOptionIcon);

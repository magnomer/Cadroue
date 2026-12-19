using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public abstract class QPresetEntry : ObservableObject;

public sealed partial class QPresetGroup : QPresetEntry
{
    [ObservableProperty] private string _qPresetGroupKey = string.Empty;
    [ObservableProperty] private string _qPresetGroupLabel = string.Empty;
    [ObservableProperty] private bool _qPresetGroupCollapse;
    [ObservableProperty] private string _qPresetGroupTip = string.Empty;
}

public sealed partial class QPresetRow : QPresetEntry
{
    [ObservableProperty] private ulong _qPresetRowId;
    public string QPresetRowName { get; set; } = string.Empty;
    [ObservableProperty] private string _qPresetRowLabel = string.Empty;
    [ObservableProperty] private string? _qPresetRowTip;
    [ObservableProperty] private string _qPresetRowBadge = string.Empty;
    [ObservableProperty] private bool _qPresetRowOrigin;
    public bool QPresetRowUser { get; set; }
    public bool QPresetRowNaming { get; set; }
    public bool QPresetRowPlacement { get; set; }
    [ObservableProperty] private bool _qPresetRowSelection;
    [ObservableProperty] private bool _qPresetRowSupport = true;
    [ObservableProperty] private bool _qPresetRowModification;
    [ObservableProperty] private bool _qPresetRowAcceptance;
    [ObservableProperty] private bool _qPresetRowReversion;
    [ObservableProperty] private bool _qPresetRowEditing;
    [ObservableProperty] private string _qPresetRowDraft = string.Empty;
    [ObservableProperty] private int _qPresetRowMarker;
}

public sealed partial class QPresetTrack : ObservableObject
{
    public uint QPresetTrackIndex { get; set; }
    [ObservableProperty] private string _qPresetTrackLabel = string.Empty;
    [ObservableProperty] private bool _qPresetTrackSelection;
    [ObservableProperty] private bool _qPresetTrackAvailability;
    [ObservableProperty] private string? _qPresetTrackTip;
}

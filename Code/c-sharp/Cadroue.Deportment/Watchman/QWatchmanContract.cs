using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QWatchmanField : ObservableObject
{
    [ObservableProperty] private string _qWatchmanFieldName = string.Empty;
    [ObservableProperty] private string _qWatchmanFieldCaption = string.Empty;
    [ObservableProperty] private double _qWatchmanFieldMinimum;
    [ObservableProperty] private double _qWatchmanFieldMaximum;
    [ObservableProperty] private double _qWatchmanFieldValue;
    [ObservableProperty] private string _qWatchmanFieldInput = string.Empty;
}

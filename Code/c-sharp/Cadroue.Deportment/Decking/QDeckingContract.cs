using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QDeckingColumn : ObservableObject
{
    [ObservableProperty] private string _qDeckingColumnWidth = string.Empty;
    [ObservableProperty] private double _qDeckingColumnMinimum;

    internal QDeckingColumn(double qDeckingValue, QDeckingUnit qDeckingUnit, double qDeckingMinimum)
    {
        QDeckingColumnValue = qDeckingValue;
        QDeckingColumnUnit = qDeckingUnit;
        QDeckingColumnMinimum = qDeckingMinimum;
    }

    internal double QDeckingColumnWeight { get; set; }
    internal double QDeckingColumnValue { get; set; }
    internal QDeckingUnit QDeckingColumnUnit { get; set; }
}

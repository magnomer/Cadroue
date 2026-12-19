using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed record QVernierCaption(
    string QVernierCaptionPosition = "",
    string QVernierCaptionMap = "",
    string QVernierInCaption = "",
    string QVernierInHint = "",
    string QVernierOutCaption = "",
    string QVernierOutHint = "");

public sealed record QVernierGesture(
    double QVernierGestureRatio,
    bool QVernierGestureMap,
    bool QVernierGestureCompletion);

public sealed record QVernierSpan(
    double QVernierSpanEdge,
    double QVernierSpanTop,
    double QVernierSpanWidth,
    double QVernierSpanHeight);

public sealed record QVernierDot(
    double QVernierDotEdge,
    double QVernierDotTop);

public sealed record QVernierBand(
    double QVernierBandEdge,
    double QVernierBandTop,
    double QVernierBandWidth,
    double QVernierBandHeight,
    string QVernierBandColor,
    double QVernierBandOpacity,
    bool QVernierBandSelection,
    string QVernierBandOrdinal,
    bool QVernierBandBadge);

public sealed record QVernierStride(
    double QVernierStrideAbscissa,
    double QVernierStrideOrigin,
    double QVernierStrideLimit,
    string QVernierStrideCaption,
    bool QVernierStridePresence);

public sealed record QVernierNotch(
    double QVernierNotchAbscissa,
    double QVernierNotchTop,
    double QVernierNotchHeight);

public sealed partial class QVernierMapState : ObservableObject
{
    [ObservableProperty] private double _qVernierWidth;
    [ObservableProperty] private double _qVernierHeight;
    [ObservableProperty] private double _qVernierRailTop;
    [ObservableProperty] private double _qVernierRailHeight;
    [ObservableProperty] private double _qVernierCoverageTop;
    [ObservableProperty] private string _qVernierWavePath = string.Empty;
    [ObservableProperty] private bool _qVernierWavePresence;
    [ObservableProperty] private bool _qVernierScopePresence;
    [ObservableProperty] private double _qVernierScopeEdge;
    [ObservableProperty] private double _qVernierScopeTop;
    [ObservableProperty] private double _qVernierScopeWidth;
    [ObservableProperty] private double _qVernierScopeHeight;
    [ObservableProperty] private double _qVernierScopeRadius;
    [ObservableProperty] private bool _qVernierRimPresence;
    [ObservableProperty] private double _qVernierShadowTop;
    [ObservableProperty] private double _qVernierSideWidth;
    [ObservableProperty] private double _qVernierRightEdge;
    [ObservableProperty] private double _qVernierGripOrigin;
    [ObservableProperty] private double _qVernierGripLimit;
    [ObservableProperty] private double _qVernierLeftGrip;
    [ObservableProperty] private double _qVernierRightGrip;
    [ObservableProperty] private bool _qVernierBodyPresence;
    [ObservableProperty] private double _qVernierBodyEdge;
    [ObservableProperty] private double _qVernierBodyTop;
    [ObservableProperty] private double _qVernierBodyWidth;
    [ObservableProperty] private double _qVernierBodyHeight;
    [ObservableProperty] private double _qVernierBodyRadius;
    [ObservableProperty] private bool _qVernierShinePresence;
    [ObservableProperty] private double _qVernierShineOrigin;
    [ObservableProperty] private double _qVernierShineLimit;
    [ObservableProperty] private double _qVernierShineTop;
    [ObservableProperty] private bool _qVernierBorderPresence;
    [ObservableProperty] private bool _qVernierNeedlePresence;
    [ObservableProperty] private double _qVernierNeedleAbscissa;

    public ObservableCollection<QVernierBand> QVernierBandList { get; } = [];
    public ObservableCollection<QVernierSpan> QVernierCoverageList { get; } = [];
    public ObservableCollection<QVernierDot> QVernierDotList { get; } = [];
}

public sealed partial class QVernierRulerState : ObservableObject
{
    [ObservableProperty] private double _qVernierWidth;
    [ObservableProperty] private double _qVernierHeight;
    [ObservableProperty] private double _qVernierTickBand;
    [ObservableProperty] private double _qVernierTrackTop;
    [ObservableProperty] private double _qVernierTrackHeight;
    [ObservableProperty] private double _qVernierCoverageTop;
    [ObservableProperty] private string _qVernierWavePath = string.Empty;
    [ObservableProperty] private bool _qVernierWavePresence;
    [ObservableProperty] private bool _qVernierNeedlePresence;
    [ObservableProperty] private double _qVernierNeedleAbscissa;
    [ObservableProperty] private string _qVernierChipCaption = string.Empty;
    [ObservableProperty] private double _qVernierChipEdge;
    [ObservableProperty] private double _qVernierChipTop;

    public ObservableCollection<QVernierStride> QVernierStrideList { get; } = [];
    public ObservableCollection<QVernierBand> QVernierBandList { get; } = [];
    public ObservableCollection<QVernierSpan> QVernierCoverageList { get; } = [];
    public ObservableCollection<QVernierNotch> QVernierNotchList { get; } = [];
}

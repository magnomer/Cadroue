using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public enum QRosterOffer : byte
{
    QRosterOfferAbsence = 0,
    QRosterOfferRenewal = 1,
    QRosterOfferCancellation = 2,
    QRosterOfferRelay = 3,
}

public sealed partial class QRosterCard : ObservableObject
{
    public Guid QRosterBatch { get; init; }
    [ObservableProperty] private string _qRosterCardTitle = string.Empty;
    [ObservableProperty] private string _qRosterCardCaption = string.Empty;
    [ObservableProperty] private bool _qRosterCardSelection;
    [ObservableProperty] private bool _qRosterCardExpansion = true;
    [ObservableProperty] private string _qRosterExpansionCaption = string.Empty;
    public ObservableCollection<QRosterFile> QRosterFileList { get; } = [];
}

public sealed partial class QRosterFile : ObservableObject
{
    [ObservableProperty] private string _qRosterFileTitle = string.Empty;
    [ObservableProperty] private bool _qRosterFileState;
    public ObservableCollection<QRosterRow> QRosterRowList { get; } = [];
}

public sealed partial class QRosterRow : ObservableObject
{
    public Guid QRosterIdentity { get; init; }
    [ObservableProperty] private string _qRosterStageLabel = string.Empty;
    [ObservableProperty] private string _qRosterStageCaption = string.Empty;
    [ObservableProperty] private bool _qRosterStageState;
    [ObservableProperty] private bool _qRosterStageEnd;
    [ObservableProperty] private string _qRosterPriorityLabel = string.Empty;
    [ObservableProperty] private string _qRosterLengthLabel = string.Empty;
    [ObservableProperty] private string _qRosterMeterLabel = string.Empty;
    [ObservableProperty] private string _qRosterRatioLabel = string.Empty;
    [ObservableProperty] private string _qRosterStateLabel = string.Empty;
    [ObservableProperty] private string _qRosterOwnerLabel = string.Empty;
    [ObservableProperty] private bool _qRosterRowSelection;
    [ObservableProperty] private string _qRosterRowCaption = string.Empty;
    [ObservableProperty] private QRosterOffer _qRosterOfferKind;
    [ObservableProperty] private string _qRosterOfferLabel = string.Empty;
}

public readonly record struct QRosterRelay(Guid QRosterRelayTarget, string QRosterRelayLabel);

public abstract record QRosterDetail;

public sealed record QRosterHeading(string QRosterHeadingLabel, bool QRosterHeadingAccent) : QRosterDetail;

public sealed record QRosterField(string QRosterFieldLabel, string QRosterFieldValue) : QRosterDetail;

public sealed record QRosterComparison(string QRosterComparisonSource, string QRosterComparisonOutput) : QRosterDetail;

public readonly record struct QRosterLink(
    string QRosterLinkPath,
    string QRosterLinkLabel,
    bool QRosterLinkState,
    string QRosterLinkCaption);

public sealed record QRosterLinkPair(
    IReadOnlyList<QRosterLink> QRosterSourceList,
    IReadOnlyList<QRosterLink> QRosterOutputList) : QRosterDetail;

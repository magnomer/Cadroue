using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QRoundsmanEntrance : ObservableObject
{
    private const string QRoundsmanPlaceholder = "…";
    private readonly LRoundsmanEntrance _lRoundsmanReception;
    private readonly QCasementEntrance _qRoundsmanCasement;
    private readonly Func<string, string> _qRoundsmanPhrase;

    [ObservableProperty] private string _qRoundsmanTitle = string.Empty;
    [ObservableProperty] private string _qRoundsmanCloseLabel = string.Empty;
    [ObservableProperty] private string _qRoundsmanRecheckLabel = string.Empty;
    [ObservableProperty] private string _qRoundsmanPackageCaption = string.Empty;
    [ObservableProperty] private string _qRoundsmanReleaseLabel = string.Empty;
    [ObservableProperty] private string _qRoundsmanReleaseValue = QRoundsmanPlaceholder;
    [ObservableProperty] private string _qRoundsmanLocationLabel = string.Empty;
    [ObservableProperty] private string _qRoundsmanLocationValue = QRoundsmanPlaceholder;
    [ObservableProperty] private string _qRoundsmanVideoCaption = string.Empty;
    [ObservableProperty] private string _qRoundsmanAudioCaption = string.Empty;
    [ObservableProperty] private string _qRoundsmanSummaryLabel = string.Empty;
    [ObservableProperty] private QRoundsmanState _qRoundsmanSummaryState = QRoundsmanState.QRoundsmanStateProbe;
    [ObservableProperty]
    private QRoundsmanBadge _qRoundsmanPackageBadge =
        new(QRoundsmanState.QRoundsmanStateProbe, string.Empty);

    private QRoundsmanEntrance(
        LRoundsmanEntrance lRoundsmanReception, QCasementEntrance lRoundsmanCasement,
        Func<string, string> lRoundsmanPhrase)
    {
        (_lRoundsmanReception, _qRoundsmanCasement, _qRoundsmanPhrase) =
            (lRoundsmanReception, lRoundsmanCasement, lRoundsmanPhrase);
        QRoundsmanRecheckAction = new RelayCommand(QRoundsmanRecheckRun);
        QRoundsmanCloseAction = new RelayCommand(QRoundsmanCloseRun);
    }

    public ObservableCollection<QRoundsmanRow> QRoundsmanVideoList { get; } = [];
    public ObservableCollection<QRoundsmanRow> QRoundsmanAudioList { get; } = [];
    public IRelayCommand QRoundsmanRecheckAction { get; }
    public IRelayCommand QRoundsmanCloseAction { get; }

    public static QRoundsmanEntrance QRoundsmanEntranceCreate(
        LRoundsmanEntrance lRoundsmanReception, QCasementEntrance lRoundsmanCasement,
        Func<string, string> lRoundsmanPhrase) =>
        new(lRoundsmanReception, lRoundsmanCasement, lRoundsmanPhrase);

    public void QRoundsmanEntranceShow()
    {
        if (_qRoundsmanCasement.QCasementEntranceCheck(QCasementKind.QCasementDiagnosticFrame))
        {
            _ = _qRoundsmanCasement.QCasementEntranceShow(
                QCasementKind.QCasementDiagnosticFrame, this, new QCasementOption());
            return;
        }

        QRoundsmanCaptionApply();
        QRoundsmanReplyApply(null);
        if (_qRoundsmanCasement.QCasementEntranceShow(
                QCasementKind.QCasementDiagnosticFrame,
                this,
                new QCasementOption(
                    QCasementModalState: false,
                    QCasementPlacementTarget: LCellarWindow.LCellarDiagnosticFrame,
                    QCasementCenterState: true)))
        {
            QRoundsmanReplyApply(_lRoundsmanReception.LRoundsmanEntranceOpen(string.Empty));
        }
    }

    public void QRoundsmanEntranceUpdate()
    {
        if (!_qRoundsmanCasement.QCasementEntranceCheck(QCasementKind.QCasementDiagnosticFrame)) { return; }
        QRoundsmanCaptionApply();
        QRoundsmanReplyApply(_lRoundsmanReception.LRoundsmanEntranceRead());
    }

    public void QRoundsmanEntranceClose() =>
        _qRoundsmanCasement.QCasementEntranceClose(QCasementKind.QCasementDiagnosticFrame);

    private void QRoundsmanRecheckRun()
    {
        LRoundsmanVerdict lRoundsmanVerdict = _lRoundsmanReception.LRoundsmanEntranceCheck(string.Empty);
        QRoundsmanReplyApply(lRoundsmanVerdict == LRoundsmanVerdict.LRoundsmanAcceptance
            ? null : new LRoundsmanReading { LRoundsmanVerdict = lRoundsmanVerdict });
    }

    private void QRoundsmanCloseRun() =>
        _qRoundsmanCasement.QCasementEntranceClose(QCasementKind.QCasementDiagnosticFrame);

    private void QRoundsmanCaptionApply()
    {
        QRoundsmanTitle = _qRoundsmanPhrase("Diagnosis.Window.Title");
        QRoundsmanCloseLabel = _qRoundsmanPhrase("Diagnosis.Button.Close");
        QRoundsmanRecheckLabel = _qRoundsmanPhrase("Diagnosis.Recheck");
        QRoundsmanPackageCaption = _qRoundsmanPhrase("Diagnosis.Group.Program");
        QRoundsmanLocationLabel = _qRoundsmanPhrase("Options.System.Location");
        QRoundsmanReleaseLabel = _qRoundsmanPhrase("Diagnosis.Version");
        QRoundsmanVideoCaption = _qRoundsmanPhrase("Diagnosis.Group.Video");
        QRoundsmanAudioCaption = _qRoundsmanPhrase("Diagnosis.Group.Audio");
    }

    private void QRoundsmanReplyApply(LRoundsmanReading? lRoundsmanReply)
    {
        QRoundsmanVideoList.Clear();
        QRoundsmanAudioList.Clear();
        LRoundsmanReading lRoundsmanReading = lRoundsmanReply.GetValueOrDefault();
        QRoundsmanState lRoundsmanState = lRoundsmanReply switch
        {
            null => QRoundsmanState.QRoundsmanStateProbe,
            { LRoundsmanVerdict: not LRoundsmanVerdict.LRoundsmanAcceptance } => QRoundsmanState.QRoundsmanStateAbsence,
            { LRoundsmanPresence: false } => QRoundsmanState.QRoundsmanStateProbe,
            { LRoundsmanRevisionPresence: false } => QRoundsmanState.QRoundsmanStateAbsence,
            _ => QRoundsmanState.QRoundsmanStateReadiness,
        };
        QRoundsmanSummaryLabel = lRoundsmanState switch
        {
            QRoundsmanState.QRoundsmanStateProbe => _qRoundsmanPhrase("Diagnosis.Summary.Checking"),
            QRoundsmanState.QRoundsmanStateAbsence => _qRoundsmanPhrase(lRoundsmanReading.LRoundsmanPresence
                ? "Diagnosis.Summary.NoProgram" : "Diagnosis.Summary.Unchecked"),
            _ when lRoundsmanReading.LRoundsmanShortfall == 0 => _qRoundsmanPhrase("Diagnosis.Summary.Ready"),
            _ => string.Format(_qRoundsmanPhrase("Diagnosis.Summary.Missing"), lRoundsmanReading.LRoundsmanShortfall),
        };
        QRoundsmanReleaseValue = lRoundsmanReading.LRoundsmanRevisionPresence
            ? lRoundsmanReading.LRoundsmanRevision : QRoundsmanPlaceholder;
        QRoundsmanLocationValue = !lRoundsmanReading.LRoundsmanPresence ? QRoundsmanPlaceholder
            : lRoundsmanReading.LRoundsmanLocationKind == LRoundsmanLocationKind.LRoundsmanLocationSearch
                ? _qRoundsmanPhrase("Diagnosis.LocationPath") : lRoundsmanReading.LRoundsmanLocationFolder;
        QRoundsmanPackageBadge = QRoundsmanBadgeBuild(lRoundsmanState);
        QRoundsmanSummaryState = lRoundsmanState switch
        {
            QRoundsmanState.QRoundsmanStateProbe => QRoundsmanState.QRoundsmanStateProbe,
            QRoundsmanState.QRoundsmanStateReadiness when lRoundsmanReading.LRoundsmanShortfall == 0 =>
                QRoundsmanState.QRoundsmanStateReadiness,
            _ => QRoundsmanState.QRoundsmanStateAbsence,
        };
        if (!lRoundsmanReading.LRoundsmanPresence) { return; }
        foreach (LRoundsmanRow lRoundsmanRow in lRoundsmanReading.LRoundsmanRowList)
        {
            ObservableCollection<QRoundsmanRow> lRoundsmanTarget =
                lRoundsmanRow.LRoundsmanGroup == LRoundsmanGroup.LRoundsmanGroupVideo
                    ? QRoundsmanVideoList : QRoundsmanAudioList;
            lRoundsmanTarget.Add(QRoundsmanRowBuild(lRoundsmanRow));
        }
    }

    private QRoundsmanRow QRoundsmanRowBuild(LRoundsmanRow lRoundsmanRow)
    {
        string lRoundsmanKey = lRoundsmanRow.LRoundsmanFeature switch
        {
            LRoundsmanFeature.LRoundsmanCurve => "Terms.Curve",
            LRoundsmanFeature.LRoundsmanBalance => "Diagnosis.Feature.Whitebalance",
            LRoundsmanFeature.LRoundsmanBalanceManual => "Diagnosis.Feature.WhitebalanceManual",
            LRoundsmanFeature.LRoundsmanRotation => "Diagnosis.Feature.Rotate",
            LRoundsmanFeature.LRoundsmanScale => "Diagnosis.Feature.Resize",
            LRoundsmanFeature.LRoundsmanDynamics => "Diagnosis.Feature.Dynamic",
            LRoundsmanFeature.LRoundsmanBrightness => "Diagnosis.Feature.Brightness",
            LRoundsmanFeature.LRoundsmanContrast => "Diagnosis.Feature.Contrast",
            LRoundsmanFeature.LRoundsmanGamma => "Diagnosis.Feature.Gamma",
            LRoundsmanFeature.LRoundsmanSaturation => "Diagnosis.Feature.Saturation",
            LRoundsmanFeature.LRoundsmanExposure => "Diagnosis.Feature.Exposure",
            LRoundsmanFeature.LRoundsmanCrop => "Diagnosis.Feature.Crop",
            LRoundsmanFeature.LRoundsmanFlip => "Diagnosis.Feature.Flip",
            LRoundsmanFeature.LRoundsmanVolume => "Diagnosis.Feature.Volume",
            LRoundsmanFeature.LRoundsmanLoudness => "Diagnosis.Feature.Loudness",
            LRoundsmanFeature.LRoundsmanEqualizer => "Diagnosis.Feature.Equalizer",
            LRoundsmanFeature.LRoundsmanHighpass => "Diagnosis.Feature.Highpass",
            LRoundsmanFeature.LRoundsmanLowpass => "Diagnosis.Feature.Lowpass",
            LRoundsmanFeature.LRoundsmanNoise => "Diagnosis.Feature.Noise",
            _ => "Diagnosis.Summary.Unchecked",
        };
        QRoundsmanState lRoundsmanState = lRoundsmanRow.LRoundsmanState switch
        {
            LRoundsmanState.LRoundsmanStateReadiness => QRoundsmanState.QRoundsmanStateReadiness,
            LRoundsmanState.LRoundsmanStateAbsence => QRoundsmanState.QRoundsmanStateAbsence,
            _ => QRoundsmanState.QRoundsmanStateProbe,
        };
        return new QRoundsmanRow(
            _qRoundsmanPhrase(lRoundsmanKey),
            string.Join(", ", lRoundsmanRow.LRoundsmanFilterList),
            QRoundsmanBadgeBuild(lRoundsmanState));
    }

    private QRoundsmanBadge QRoundsmanBadgeBuild(QRoundsmanState lRoundsmanState) =>
        new(lRoundsmanState, _qRoundsmanPhrase(lRoundsmanState switch
        {
            QRoundsmanState.QRoundsmanStateReadiness => "Encoder.Verification.Available",
            QRoundsmanState.QRoundsmanStateAbsence => "Encoder.Verification.Unavailable",
            _ => "Encoder.Verification.Checking",
        }));
}

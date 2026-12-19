using Cadroue.Capsule;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QMissiveEntrance : ObservableObject
{
    private readonly QCasementEntrance _qMissiveCasement;
    private readonly Func<string, string> _qMissivePhrase;
    private QMissiveChoice _qMissiveChoice = QMissiveChoice.QMissiveDeclination;

    [ObservableProperty] private string _qMissiveTitle = string.Empty;
    [ObservableProperty] private string _qMissiveBody = string.Empty;
    [ObservableProperty] private string _qMissiveConfirmLabel = string.Empty;
    [ObservableProperty] private string _qMissiveCancelLabel = string.Empty;
    [ObservableProperty] private bool _qMissiveCancelState;
    [ObservableProperty] private bool _qMissiveDefaultState;
    [ObservableProperty] private QMissiveTone _qMissiveTone;

    private QMissiveEntrance(QCasementEntrance lMissiveCasement, Func<string, string> lMissivePhrase)
    {
        (_qMissiveCasement, _qMissivePhrase) = (lMissiveCasement, lMissivePhrase);
        QMissiveConfirmAction = new RelayCommand(QMissiveConfirmRun);
        QMissiveCancelAction = new RelayCommand(QMissiveCancelRun);
    }

    public IRelayCommand QMissiveConfirmAction { get; }
    public IRelayCommand QMissiveCancelAction { get; }

    public static QMissiveEntrance QMissiveEntranceCreate(
        QCasementEntrance lMissiveCasement, Func<string, string> lMissivePhrase) =>
        new(lMissiveCasement, lMissivePhrase);

    public bool QMissiveEntranceShow(string lMissiveCaption, string lMissiveBody) =>
        QMissiveDialogRun(
            QMissiveTone.QMissiveCautionTone, lMissiveCaption, lMissiveBody,
            _qMissivePhrase("Terms.OK"), null, true)
        is not null;

    public bool QMissiveEntranceConfirm(
        string lMissiveCaption, string lMissiveBody, string lMissiveAcceptance, string lMissiveKeep) =>
        QMissiveDialogRun(
            QMissiveTone.QMissiveAlertTone, lMissiveCaption, lMissiveBody,
            lMissiveAcceptance, lMissiveKeep, false)
        is QMissiveChoice.QMissiveAcceptance;

    private QMissiveChoice? QMissiveDialogRun(
        QMissiveTone lMissiveTone, string lMissiveCaption, string lMissiveBody,
        string lMissiveAcceptance, string? lMissiveDecline, bool lMissiveDefault)
    {
        if (_qMissiveCasement.QCasementEntranceCheck(QCasementKind.QCasementPromptFrame)) { return null; }
        QMissiveTone = lMissiveTone;
        QMissiveTitle = lMissiveCaption;
        QMissiveBody = lMissiveBody;
        QMissiveConfirmLabel = lMissiveAcceptance;
        QMissiveCancelLabel = lMissiveDecline ?? string.Empty;
        QMissiveCancelState = lMissiveDecline is not null;
        QMissiveDefaultState = lMissiveDefault;
        _qMissiveChoice = QMissiveChoice.QMissiveDeclination;

        bool lMissiveState = _qMissiveCasement.QCasementEntranceShow(
            QCasementKind.QCasementPromptFrame,
            this,
            new QCasementOption(
                QCasementModalState: true,
                QCasementPlacementTarget: LCellarWindow.LCellarPromptFrame,
                QCasementCenterState: true));

        return lMissiveState ? _qMissiveChoice : null;
    }

    private void QMissiveConfirmRun()
    {
        _qMissiveChoice = QMissiveChoice.QMissiveAcceptance;
        _qMissiveCasement.QCasementEntranceClose(QCasementKind.QCasementPromptFrame);
    }

    private void QMissiveCancelRun()
    {
        _qMissiveChoice = QMissiveChoice.QMissiveDeclination;
        _qMissiveCasement.QCasementEntranceClose(QCasementKind.QCasementPromptFrame);
    }
}

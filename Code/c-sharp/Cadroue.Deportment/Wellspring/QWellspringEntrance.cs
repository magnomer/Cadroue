using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QWellspringEntrance : ObservableObject
{
    private readonly LRoverEntrance _lWellspringRover;
    private readonly QVitrineEntrance _qWellspringVitrine;
    private readonly QMissiveEntrance _qWellspringMissive;
    private readonly LFootageEntrance _qWellspringFootage;
    private readonly Func<string, string> _qWellspringPhrase;
    private bool _qWellspringOpenFlag;

    [ObservableProperty] private string _qWellspringPath = string.Empty;
    [ObservableProperty] private string _qWellspringPlaceholder = string.Empty;

    private QWellspringEntrance(
        LRoverEntrance lWellspringRover, QVitrineEntrance lWellspringVitrine, QMissiveEntrance lWellspringMissive,
        LFootageEntrance lWellspringFootage, Func<string, string> lWellspringPhrase)
    {
        (_lWellspringRover, _qWellspringVitrine, _qWellspringMissive, _qWellspringFootage, _qWellspringPhrase) =
            (lWellspringRover, lWellspringVitrine, lWellspringMissive, lWellspringFootage, lWellspringPhrase);
        QWellspringOpenAction = new RelayCommand(QWellspringOpenRun);
        QWellspringCommitAction = new RelayCommand(QWellspringCommitRun);
    }

    public IRelayCommand QWellspringOpenAction { get; }
    public IRelayCommand QWellspringCommitAction { get; }

    public event Action<string>? QWellspringNoticeAlteration;

    public static QWellspringEntrance QWellspringEntranceCreate(
        LRoverEntrance lWellspringRover, QVitrineEntrance lWellspringVitrine, QMissiveEntrance lWellspringMissive,
        LFootageEntrance lWellspringFootage, Func<string, string> lWellspringPhrase) =>
        new(lWellspringRover, lWellspringVitrine, lWellspringMissive, lWellspringFootage, lWellspringPhrase);

    public void QWellspringEntranceOpen()
    {
        if (_qWellspringOpenFlag) { return; }
        _qWellspringOpenFlag = true;
        _qWellspringVitrine.QVitrineEntranceDismissal += QWellspringClear;
        QWellspringPlaceholder = _qWellspringPhrase("Source.Empty.Notice");
        QWellspringEntranceShow(string.Empty);
        QWellspringEntranceSync();
    }

    public void QWellspringEntranceSelect(string? lWellspringPath)
    {
        if (lWellspringPath is null || !_qWellspringOpenFlag) { return; }
        if (_qWellspringFootage.LFootageEntranceOpen(lWellspringPath) == 1) { return; }
        QWellspringEntranceSync();
        QWellspringAlertShow(new(_qWellspringPhrase("Source.Dialog.Open"),
            string.Format(_qWellspringPhrase("Dais.Fault.Open"), _qWellspringPhrase("Dais.Fault.Unknown"))));
    }

    public void QWellspringEntranceSync()
    {
        if (!_qWellspringOpenFlag) { return; }
        QWellspringEntranceSync(_qWellspringFootage.LFootageEntranceRead());
    }

    public void QWellspringEntranceSync(LFootageReading lWellspringReading)
    {
        if (!_qWellspringOpenFlag) { return; }
        QWellspringEntranceShow(lWellspringReading.LFootagePath);
        _qWellspringVitrine.QVitrineEntranceSelect(lWellspringReading.LFootagePath);
        _qWellspringVitrine.QVitrineAudioSet((lWellspringReading.LFootageState & 1) != 0);
        QWellspringNoticeShow(
            (lWellspringReading.LFootageState & 2) != 0 ? _qWellspringPhrase("Dais.Fault.Unplayable") : string.Empty);
    }

    public void QWellspringEntranceClose()
    {
        if (!_qWellspringOpenFlag) { return; }
        _qWellspringOpenFlag = false;
        _qWellspringVitrine.QVitrineEntranceDismissal -= QWellspringClear;
        QWellspringNoticeShow(string.Empty);
        _qWellspringVitrine.QVitrineEntranceSelect(string.Empty);
        _qWellspringVitrine.QVitrineAudioSet(false);
        QWellspringPath = string.Empty;
    }

    public void QWellspringEntranceShow(string lWellspringPath) => QWellspringPath = lWellspringPath;

    public void QWellspringAlertShow(QWellspringNotice lWellspringNotice)
    {
        if (_qWellspringOpenFlag)
        {
            _ = _qWellspringMissive.QMissiveEntranceShow(
                lWellspringNotice.QWellspringCaption, lWellspringNotice.QWellspringBody);
        }
        else
        {
            QWellspringNoticeShow(lWellspringNotice.QWellspringBody);
        }
    }

    private void QWellspringNoticeShow(string lWellspringMessage) =>
        QWellspringNoticeAlteration?.Invoke(lWellspringMessage);

    private void QWellspringClear()
    {
        if (_qWellspringFootage.LFootageEntranceClose() != 1)
        {
            QWellspringAlertShow(new(_qWellspringPhrase("Terms.Close"),
                string.Format(_qWellspringPhrase("Dais.Fault.Close"), _qWellspringPhrase("Dais.Fault.Unknown"))));
        }
    }

    private void QWellspringOpenRun()
    {
        if (!_qWellspringOpenFlag) { return; }
        LRoverSheet lWellspringSheet = new(
            LRoverKind.LRoverKindFile, _qWellspringPhrase("Viewer.Dialog.OpenTitle"),
            _qWellspringPhrase("Viewer.Dialog.MediaFilter"), string.Empty, string.Empty, string.Empty);
        if (_lWellspringRover.LRoverEntranceShow(lWellspringSheet) is LRoverSelection lWellspringPick
            && lWellspringPick.LRoverSelectionPaths.FirstOrDefault() is { Length: > 0 } lWellspringPath)
        {
            QWellspringEntranceSelect(lWellspringPath);
        }
    }

    private void QWellspringCommitRun()
    {
        if (!_qWellspringOpenFlag || QWellspringPath.Length == 0) { return; }
        QWellspringEntranceSelect(QWellspringPath);
    }
}

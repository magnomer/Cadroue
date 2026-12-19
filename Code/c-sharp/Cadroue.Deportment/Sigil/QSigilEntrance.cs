using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QSigilEntrance : ObservableObject
{
    private readonly Func<string, string> _qSigilPhrase;

    [ObservableProperty] private bool _qSigilTrayState;
    [ObservableProperty] private string _qSigilOptionsLabel = "Options";
    [ObservableProperty] private string _qSigilChordLabel = "Shortcuts";
    [ObservableProperty] private string _qSigilJournalLabel = "Log";
    [ObservableProperty] private string _qSigilAboutLabel = "About";
    [ObservableProperty] private string _qSigilExitLabel = "Exit";

    private QSigilEntrance(Func<string, string> lSigilPhrase)
    {
        _qSigilPhrase = lSigilPhrase;
        QSigilTrayAction = new RelayCommand(QSigilTrayOpen);
        QSigilOptionsAction = new RelayCommand(QSigilOptionsRun);
        QSigilChordAction = new RelayCommand(QSigilChordRun);
        QSigilJournalAction = new RelayCommand(QSigilJournalRun);
        QSigilAboutAction = new RelayCommand(QSigilAboutRun);
        QSigilExitAction = new RelayCommand(QSigilExitRun);
        QSigilEntranceUpdate();
    }

    public event Action<QSigilSelection>? QSigilEntranceSelection;

    public IRelayCommand QSigilTrayAction { get; }
    public IRelayCommand QSigilOptionsAction { get; }
    public IRelayCommand QSigilChordAction { get; }
    public IRelayCommand QSigilJournalAction { get; }
    public IRelayCommand QSigilAboutAction { get; }
    public IRelayCommand QSigilExitAction { get; }

    public static QSigilEntrance QSigilEntranceCreate(Func<string, string> lSigilPhrase) =>
        new(lSigilPhrase);

    private void QSigilEntranceUpdate()
    {
        QSigilOptionsLabel = QSigilPhraseRead("Chrome.Menu.Options", "Options");
        QSigilChordLabel = QSigilPhraseRead("Chrome.Menu.Shortcuts", "Shortcuts");
        QSigilJournalLabel = QSigilPhraseRead("Chrome.Menu.Log", "Log");
        QSigilAboutLabel = QSigilPhraseRead("Chrome.Menu.About", "About");
        QSigilExitLabel = QSigilPhraseRead("Chrome.Menu.Exit", "Exit");
    }

    private string QSigilPhraseRead(string lSigilKey, string lSigilFallback)
    {
        string lSigilCaption = _qSigilPhrase(lSigilKey);
        return !string.IsNullOrEmpty(lSigilCaption) && lSigilCaption != lSigilKey
            ? lSigilCaption : lSigilFallback;
    }

    private void QSigilTrayOpen() => QSigilTrayState = true;
    private void QSigilOptionsRun() => QSigilEntranceSelection?.Invoke(new(QSigilItem.QSigilOptionsItem));
    private void QSigilChordRun() => QSigilEntranceSelection?.Invoke(new(QSigilItem.QSigilChordItem));
    private void QSigilJournalRun() => QSigilEntranceSelection?.Invoke(new(QSigilItem.QSigilJournalItem));
    private void QSigilAboutRun() => QSigilEntranceSelection?.Invoke(new(QSigilItem.QSigilAboutItem));
    private void QSigilExitRun() => QSigilEntranceSelection?.Invoke(new(QSigilItem.QSigilExitItem));
}

using System.Globalization;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QColophonEntrance : ObservableObject
{
    private const int QColophonLimit = 10;
    private const double QColophonSpan = 1.5;

    private readonly QSigilEntrance _qColophonSigil;
    private readonly QCasementEntrance _qColophonCasement;
    private readonly LClockEntrance _lColophonClock;
    private readonly LTroupeEntrance? _lColophonTroupe;
    private readonly Func<string, string> _qColophonPhrase;
    private bool _qColophonOpenFlag;
    private Action? _qColophonTimer;
    private string _qColophonNumber = string.Empty;
    private string? _qColophonProject;
    private string? _qColophonNotice;
    private int _qColophonCount;

    [ObservableProperty] private string _qColophonTitle = string.Empty;
    [ObservableProperty] private string _qColophonSealName = string.Empty;
    [ObservableProperty] private string _qColophonBrand = string.Empty;
    [ObservableProperty] private string _qColophonVersion = string.Empty;
    [ObservableProperty] private string _qColophonProjectLabel = string.Empty;
    [ObservableProperty] private bool _qColophonProjectState;
    [ObservableProperty] private bool _qColophonDeveloperState;
    [ObservableProperty] private string _qColophonDeveloperLabel = string.Empty;
    [ObservableProperty] private string _qColophonCreditTitle = string.Empty;
    [ObservableProperty] private string _qColophonLicenseLabel = string.Empty;
    [ObservableProperty] private string _qColophonNoticeLabel = string.Empty;
    [ObservableProperty] private bool _qColophonNoticeState;
    [ObservableProperty] private string _qColophonCloseLabel = string.Empty;

    private QColophonEntrance(
        QSigilEntrance lColophonSigil, QCasementEntrance lColophonCasement, LClockEntrance lColophonClock,
        Func<string, string> lColophonPhrase, LTroupeEntrance? lColophonTroupe)
    {
        (_qColophonSigil, _qColophonCasement, _lColophonClock, _qColophonPhrase, _lColophonTroupe) =
            (lColophonSigil, lColophonCasement, lColophonClock, lColophonPhrase, lColophonTroupe);
        QColophonSealAction = new RelayCommand(QColophonSealHandle);
        QColophonProjectAction = new RelayCommand(() => QColophonLinkOpen(_qColophonProject));
        QColophonCreditAction = new RelayCommand<string>(QColophonLinkOpen);
        QColophonNoticeAction = new RelayCommand(() => QColophonLinkOpen(_qColophonNotice));
        QColophonCloseAction = new RelayCommand(QColophonCloseRun);
    }

    public event Action<string>? QColophonEntranceLink;

    public IReadOnlyList<QColophonCredit> QColophonCreditList { get; } =
    [
        new("FFmpeg", "https://ffmpeg.org"),
        new("FlyleafLib", "https://github.com/SuRGeoNix/Flyleaf"),
        new("MPV", "https://mpv.io"),
        new("SharpVectors", "https://github.com/ElinamLLC/SharpVectors"),
    ];

    public IRelayCommand QColophonSealAction { get; }
    public IRelayCommand QColophonProjectAction { get; }
    public IRelayCommand<string> QColophonCreditAction { get; }
    public IRelayCommand QColophonNoticeAction { get; }
    public IRelayCommand QColophonCloseAction { get; }

    public static QColophonEntrance QColophonEntranceCreate(
        QSigilEntrance lColophonSigil, QCasementEntrance lColophonCasement, LClockEntrance lColophonClock,
        Func<string, string> lColophonPhrase, LTroupeEntrance? lColophonTroupe = null) =>
        new(lColophonSigil, lColophonCasement, lColophonClock, lColophonPhrase, lColophonTroupe);

    public void QColophonEntranceOpen()
    {
        if (_qColophonOpenFlag) { return; }
        _qColophonOpenFlag = true;
        _qColophonSigil.QSigilEntranceSelection += QColophonSelect;
    }

    public void QColophonEntranceApply(QColophonDetail lColophonDetail)
    {
        _qColophonNumber = lColophonDetail.QColophonVersion;
        QColophonVersion = QColophonLabelFormat();
        _qColophonProject = lColophonDetail.QColophonProject;
        _qColophonNotice = lColophonDetail.QColophonNotice;
    }

    public void QColophonEntranceClose()
    {
        if (!_qColophonOpenFlag) { return; }
        _qColophonOpenFlag = false;
        _qColophonSigil.QSigilEntranceSelection -= QColophonSelect;
        QColophonTimerClear();
    }

    private void QColophonSelect(QSigilSelection lColophonSelection)
    {
        if (lColophonSelection.QSigilSelectionItem is QSigilItem.QSigilAboutItem) { QColophonEntranceShow(); }
    }

    private void QColophonEntranceShow()
    {
        QColophonTitle = _qColophonPhrase("About.Window.Title");
        QColophonSealName = _qColophonPhrase("About.Emblem.Name");
        QColophonBrand = _qColophonPhrase("Terms.Cadroue");
        QColophonVersion = QColophonLabelFormat();
        QColophonCreditTitle = _qColophonPhrase("About.Credits.Title");
        QColophonLicenseLabel = _qColophonPhrase("About.Licenses.Label");
        QColophonDeveloperLabel = _qColophonPhrase("About.Developer.Active");
        QColophonDeveloperState = _lColophonTroupe is not null
            && _lColophonTroupe.LTroupeSnapshotRead() is
            { LTroupePresence: true, LTroupeSnapshot.LTroupeDeveloperMode: true };
        QColophonCloseLabel = _qColophonPhrase("About.Button.Close");
        QColophonProjectLabel = _qColophonProject ?? string.Empty;
        QColophonProjectState = !string.IsNullOrEmpty(_qColophonProject);
        QColophonNoticeLabel = _qColophonPhrase("About.Licenses.Link");
        QColophonNoticeState = !string.IsNullOrEmpty(_qColophonNotice);
        _qColophonCount = 0;

        _ = _qColophonCasement.QCasementEntranceShow(
            QCasementKind.QCasementAboutFrame,
            this,
            new QCasementOption(
                QCasementModalState: true,
                QCasementTintState: true,
                QCasementPlacementTarget: LCellarWindow.LCellarAboutFrame,
                QCasementClampState: true,
                QCasementCenterState: true,
                QCasementCloseHandler: QColophonTimerClear));
    }

    private void QColophonSealHandle()
    {
        QColophonTimerClear();
        _qColophonCount++;
        if (_qColophonCount < QColophonLimit)
        {
            _qColophonTimer = _lColophonClock.LClockEntranceStart(
                new LClockSpan(TimeSpan.FromSeconds(QColophonSpan)), () => _qColophonCount = 0);
            return;
        }
        _qColophonCount = 0;
        if (_lColophonTroupe is null) { return; }
        LTroupeToggleReply lColophonReply = _lColophonTroupe.LTroupeDeveloperToggle();
        if (lColophonReply.LTroupeVerdict is LTroupeVerdict.LTroupeAcceptance or LTroupeVerdict.LTroupeStasis)
        { QColophonDeveloperState = lColophonReply.LTroupeDeveloperStatus; }
    }

    private void QColophonTimerClear()
    {
        _qColophonTimer?.Invoke();
        _qColophonTimer = null;
    }

    private string QColophonLabelFormat() =>
        string.Format(CultureInfo.CurrentCulture, _qColophonPhrase("About.Version.Format"), _qColophonNumber);

    private void QColophonLinkOpen(string? lColophonAddress)
    {
        if (!string.IsNullOrEmpty(lColophonAddress)) { QColophonEntranceLink?.Invoke(lColophonAddress); }
    }

    private void QColophonCloseRun() =>
        _qColophonCasement.QCasementEntranceClose(QCasementKind.QCasementAboutFrame);
}

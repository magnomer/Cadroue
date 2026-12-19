namespace Cadroue.Deportment;

public enum QSigilItem
{
    QSigilOptionsItem,
    QSigilChordItem,
    QSigilJournalItem,
    QSigilAboutItem,
    QSigilExitItem,
}

public sealed record QSigilSelection(QSigilItem QSigilSelectionItem);

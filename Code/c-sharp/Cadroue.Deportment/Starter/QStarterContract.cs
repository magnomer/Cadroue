namespace Cadroue.Deportment;

public enum QStarterKind : byte
{
    QStarterKindAbsence = 0,
    QStarterKindDivision = 1,
    QStarterKindEdit = 2,
    QStarterKindFix = 3,
    QStarterKindAudio = 4,
    QStarterKindConversion = 5,
    QStarterKindMerger = 6,
    QStarterKindChannel = 7,
    QStarterKindBatch = 8,
}

public readonly record struct QStarterOption(
    int QStarterOptionIndex,
    string QStarterOptionLabel,
    QStarterKind QStarterOptionKind,
    bool QStarterOptionSelection);

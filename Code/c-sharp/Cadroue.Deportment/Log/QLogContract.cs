namespace Cadroue.Deportment;

public enum QLogKind : byte
{
    QLogKindInfo = 0,
    QLogKindLoading = 1,
    QLogKindCaution = 2,
    QLogKindFault = 3,
    QLogKindInteraction = 4,
    QLogKindUi = 5,
    QLogKindWork = 6,
    QLogKindMedia = 7,
}

public readonly record struct QLogRow(
    int QLogRowNumber,
    string QLogRowTime,
    QLogKind QLogRowKind,
    string QLogKindLabel,
    string QLogRowSummary,
    string QLogRowDetail,
    string QLogRowSpan,
    bool QLogDetailState,
    bool QLogExpandState,
    string QLogChipLabel);

public readonly record struct QLogFile(
    string QLogFilePath,
    string QLogFileLabel,
    bool QLogCurrentState);

public readonly record struct QLogCategory(
    QLogKind QLogCategoryKind,
    string QLogCategoryLabel,
    bool QLogCategoryState);

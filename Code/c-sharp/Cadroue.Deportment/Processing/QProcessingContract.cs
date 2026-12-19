namespace Cadroue.Deportment;

public readonly record struct QProcessingRow(
    string QProcessingRowKey,
    string QProcessingRowLabel,
    string QProcessingRowNumber,
    bool QProcessingRowSelection,
    bool QProcessingRowActivity,
    bool QProcessingRowAccess);

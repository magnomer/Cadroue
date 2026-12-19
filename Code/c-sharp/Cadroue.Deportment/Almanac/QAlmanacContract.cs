namespace Cadroue.Deportment;

public enum QAlmanacTone : byte
{
    QAlmanacToneBody = 0,
    QAlmanacToneReadiness = 1,
    QAlmanacToneFault = 2,
}

public readonly record struct QAlmanacChip(
    QAlmanacTone QAlmanacChipTone,
    string QAlmanacChipLabel,
    bool QAlmanacChipDivider,
    string? QAlmanacChipTip = null);

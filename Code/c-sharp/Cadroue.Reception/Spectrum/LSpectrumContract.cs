#nullable enable

namespace Cadroue.Reception;

public enum LSpectrumVerdict : byte
{
    LSpectrumAcceptance = 1,
    LSpectrumRefusalValidity = 2,
    LSpectrumRefusalReservation = 3,
    LSpectrumRefusalAbsence = 4,
    LSpectrumRefusalStorage = 5
}

public readonly record struct LSpectrumEntry(
    string LSpectrumEntryKey,
    bool LSpectrumStockFlag,
    bool LSpectrumRemovableFlag,
    string[] LSpectrumColors);

public readonly record struct LSpectrumCollection(
    string LSpectrumCollectionFolder,
    LSpectrumEntry[] LSpectrumEntries);

public readonly record struct LSpectrumCollectionReply(
    bool LSpectrumPresence,
    LSpectrumCollection LSpectrumCollection);

public readonly record struct LSpectrumColorsReply(
    bool LSpectrumPresence,
    string[] LSpectrumColors);

public readonly record struct LSpectrumImportReply(
    LSpectrumVerdict LSpectrumVerdict,
    string LSpectrumKey);

public readonly record struct LSpectrumReply(
    LSpectrumVerdict LSpectrumVerdict,
    string LSpectrumDetail);

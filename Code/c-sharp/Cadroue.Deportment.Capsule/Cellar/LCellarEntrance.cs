using System.Globalization;
using System.IO;

namespace Cadroue.Capsule;

public sealed class LCellarEntrance
{
    private readonly Lock _lCellarEntranceGate = new();
    private readonly string _lCellarEntranceHome;
    private List<LCellarEntry>? _lCellarEntranceStore;

    private LCellarEntrance(string lCellarHomePath) => _lCellarEntranceHome = lCellarHomePath;

    public static string LCellarEntranceHome { get; } = LCellarKey.LCellarKeyHome;

    public static LCellarEntrance LCellarEntranceCreate() =>
        LCellarEntranceCreate(AppContext.GetData(LCellarEntranceHome) as string,
            Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData));

    public static LCellarEntrance LCellarEntranceCreate(string? lCellarOverridePath, string lCellarProfilePath) =>
        new(string.IsNullOrWhiteSpace(lCellarOverridePath)
            ? Path.Join(lCellarProfilePath, LCellarKey.LCellarKeyFolder)
            : lCellarOverridePath.Trim());

    public static bool LCellarFolderCheck(string lCellarFolder) =>
        !string.IsNullOrWhiteSpace(lCellarFolder) && Directory.Exists(lCellarFolder);

    public static (bool Program, bool Library) LCellarMediaCheck(string lCellarFolder)
    {
        if (string.IsNullOrWhiteSpace(lCellarFolder) || !Directory.Exists(lCellarFolder))
        {
            return (false, false);
        }

        bool lCellarProgram = File.Exists(Path.Join(lCellarFolder, "ffmpeg.exe"));
        bool lCellarLibrary = LCellarFileCheck(lCellarFolder, "avcodec*.dll")
            && LCellarFileCheck(lCellarFolder, "avformat*.dll")
            && LCellarFileCheck(lCellarFolder, "avutil*.dll")
            && LCellarFileCheck(lCellarFolder, "swscale*.dll")
            && LCellarFileCheck(lCellarFolder, "swresample*.dll");
        return (lCellarProgram, lCellarLibrary);
    }

    private static bool LCellarFileCheck(string lCellarFolder, string lCellarPattern)
    {
        try
        {
            return Directory.EnumerateFiles(lCellarFolder, lCellarPattern, SearchOption.TopDirectoryOnly).Any();
        }
        catch (Exception lCellarException)
            when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
        {
            return false;
        }
    }

    public static long LCellarSizeRead(string lCellarFolder)
    {
        if (string.IsNullOrWhiteSpace(lCellarFolder) || !Directory.Exists(lCellarFolder))
        {
            return 0;
        }

        long lCellarTotal = 0;
        try
        {
            EnumerationOptions lCellarOption = new()
            {
                RecurseSubdirectories = true,
                IgnoreInaccessible = true,
            };
            foreach (string lCellarFile in Directory.EnumerateFiles(lCellarFolder, "*", lCellarOption))
            {
                try
                {
                    lCellarTotal += new FileInfo(lCellarFile).Length;
                }
                catch (Exception lCellarException)
                    when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
                {
                }
            }
        }
        catch (Exception lCellarException)
            when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
        {
            return lCellarTotal;
        }

        return lCellarTotal;
    }

    public LCellarLookup<Entry> LCellarEntranceRead<Entry>() where Entry : LCellarEntry =>
        LCellarEntranceRead(LCellarCatalogue.LCellarCatalogueFind<Entry>);

    public LCellarLookup<LCellarPlacement> LCellarEntranceRead(LCellarWindow lCellarWindow) =>
        LCellarFrame.LCellarFrameNormalize(LCellarEntranceRead(lCellarEntries =>
            LCellarCatalogue.LCellarCatalogueFind(lCellarEntries, lCellarWindow)));

    public LCellarLookup<LCellarShelf> LCellarEntranceRead(string lCellarKey) =>
        LCellarEntranceRead(lCellarEntries => LCellarCatalogue.LCellarCatalogueFind(lCellarEntries, lCellarKey));

    public LCellarLookup<LCellarPane> LCellarEntranceRead(string lCellarScene, int lCellarTab, int lCellarPanel) =>
        LCellarEntranceRead(lCellarEntries =>
            LCellarCatalogue.LCellarCatalogueFind(lCellarEntries, lCellarScene, lCellarTab, lCellarPanel));

    public LCellarReceipt LCellarEntranceSave(LCellarEntry lCellarEntry)
    {
        if (!LCellarGuard.LCellarGuardCheck(lCellarEntry))
        {
            return new(LCellarVerdict.LCellarStatusRefusal);
        }

        if (lCellarEntry is LCellarPlacement lCellarPlacement)
        {
            lCellarEntry = LCellarFrame.LCellarFrameNormalize(lCellarPlacement);
        }

        lock (_lCellarEntranceGate)
        {
            List<LCellarEntry>? lCellarEntries = _lCellarEntranceStore is { } lCellarStore
                ? new List<LCellarEntry>(lCellarStore)
                : null;
            if (lCellarEntries is null)
            {
                (lCellarEntries, LCellarFinding lCellarFinding, _) = LCellarEntranceOpen();
                if (lCellarEntries is null)
                {
                    if (lCellarFinding != LCellarFinding.LCellarFindingSpoilage)
                    {
                        return new(LCellarVerdict.LCellarStatusDenial);
                    }

                    if (LCellarEntranceMove() is
                        { LCellarReceiptStatus: not LCellarVerdict.LCellarStatusSpoilage } lCellarFault)
                    {
                        return lCellarFault;
                    }

                    lCellarEntries = [];
                }
            }

            LCellarCatalogue.LCellarCatalogueSet(lCellarEntries, lCellarEntry);
            LCellarReceipt lCellarReceipt = LCellarEntranceWrite(LCellarSheet.LCellarSheetFormat(lCellarEntries));
            if (lCellarReceipt.LCellarReceiptStatus == LCellarVerdict.LCellarStatusSuccess)
            {
                _lCellarEntranceStore = lCellarEntries;
            }

            return lCellarReceipt;
        }
    }

    private LCellarLookup<Entry> LCellarEntranceRead<Entry>(
        Func<IReadOnlyList<LCellarEntry>, LCellarLookup<Entry>> lCellarFinder) where Entry : LCellarEntry
    {
        lock (_lCellarEntranceGate)
        {
            if (_lCellarEntranceStore is { } lCellarStore)
            {
                return lCellarFinder(lCellarStore);
            }

            (List<LCellarEntry>? lCellarEntries, LCellarFinding lCellarFinding, string lCellarRefusal) =
                LCellarEntranceOpen();
            if (lCellarEntries is null)
            {
                return new(null, lCellarFinding, lCellarRefusal);
            }

            _lCellarEntranceStore = lCellarEntries;
            return lCellarFinder(lCellarEntries);
        }
    }

    private (List<LCellarEntry>?, LCellarFinding, string) LCellarEntranceOpen()
    {
        string lCellarContent;
        try
        {
            lCellarContent = File.ReadAllText(Path.Join(_lCellarEntranceHome, LCellarKey.LCellarKeyName));
        }
        catch (IOException lCellarException)
        {
            return lCellarException is FileNotFoundException or DirectoryNotFoundException
                ? ([], LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue)
                : (null, LCellarFinding.LCellarFindingDenial, lCellarException.Message);
        }
        catch (Exception lCellarException)
            when (lCellarException is UnauthorizedAccessException or ArgumentException)
        {
            return (null, LCellarFinding.LCellarFindingDenial, lCellarException.Message);
        }

        return LCellarSheet.LCellarSheetParse(lCellarContent) is { } lCellarEntries
            ? (lCellarEntries, LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue)
            : (null, LCellarFinding.LCellarFindingSpoilage, LCellarKey.LCellarEmptyValue);
    }

    private LCellarReceipt LCellarEntranceWrite(string lCellarContent)
    {
        string lCellarTempPath = Path.Join(_lCellarEntranceHome, LCellarKey.LCellarKeyTemp);
        string lCellarTargetPath = Path.Join(_lCellarEntranceHome, LCellarKey.LCellarKeyName);
        try
        {
            _ = Directory.CreateDirectory(_lCellarEntranceHome);
            File.WriteAllText(lCellarTempPath, lCellarContent);
            File.Move(lCellarTempPath, lCellarTargetPath, true);
            return new(LCellarVerdict.LCellarStatusSuccess);
        }
        catch (Exception lCellarException)
            when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
        {
            LCellarEntranceDelete(lCellarTempPath);
            return new(LCellarVerdict.LCellarStatusDenial);
        }
    }

    private LCellarReceipt LCellarEntranceMove()
    {
        try
        {
            string lCellarSource = Path.Join(_lCellarEntranceHome, LCellarKey.LCellarKeyName);
            string lCellarBase = Path.Join(_lCellarEntranceHome, LCellarKey.LCellarKeyQuarantine);
            string lCellarPath = lCellarBase;
            for (int lCellarIndex = 1; File.Exists(lCellarPath); lCellarIndex++)
            {
                lCellarPath = string.Concat(lCellarBase, ".", lCellarIndex.ToString(CultureInfo.InvariantCulture));
            }

            File.Move(lCellarSource, lCellarPath, false);
            return new(LCellarVerdict.LCellarStatusSpoilage);
        }
        catch (Exception lCellarException)
            when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
        {
            return new(LCellarVerdict.LCellarStatusDenial);
        }
    }

    private static void LCellarEntranceDelete(string lCellarSurplusPath)
    {
        try
        {
            File.Delete(lCellarSurplusPath);
        }
        catch (Exception lCellarException)
            when (lCellarException is IOException or UnauthorizedAccessException or ArgumentException)
        {
        }
    }
}

using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.RegularExpressions;
using MessageBox = System.Windows.MessageBox;

namespace Cadroue.Capsule;

public sealed class LIgnitionEntrance
{
    private static readonly Regex LIgnitionTokenPattern = new(@"\{([A-Za-z][\w.]+)\}", RegexOptions.Compiled);

    public static string LIgnitionPathRead(string lIgnitionFile) =>
        Path.Combine(AppContext.BaseDirectory, lIgnitionFile);

    public static nint LIgnitionLibraryOpen(string lIgnitionFile) =>
        NativeLibrary.Load(LIgnitionPathRead(lIgnitionFile));

    public static void LIgnitionLibraryClose(nint lIgnitionLibrary) =>
        NativeLibrary.Free(lIgnitionLibrary);

    public static void LIgnitionNoticeShow(string lIgnitionMessage) =>
        _ = MessageBox.Show(lIgnitionMessage, "Cadroue");

    private static Dictionary<string, string> LIgnitionPhraseRead(string lIgnitionPath)
    {
        try
        {
            return JsonSerializer.Deserialize<Dictionary<string, string>>(File.ReadAllText(lIgnitionPath)) ?? [];
        }
        catch (Exception lError)
        {
            LIgnitionNoticeShow(lError.Message);
            return [];
        }
    }

    public static Func<string, string> LIgnitionLanguageRead(string? lIgnitionChoice = null)
    {
        string lIgnitionFolder = LIgnitionPathRead("localization");
        Dictionary<string, string> lIgnitionDictionary = LIgnitionPhraseRead(Path.Combine(lIgnitionFolder, "en.json"));
        string lIgnitionLanguage = string.IsNullOrWhiteSpace(lIgnitionChoice)
            ? CultureInfo.CurrentUICulture.TwoLetterISOLanguageName
            : lIgnitionChoice.Trim();
        string lIgnitionPath = Path.Combine(lIgnitionFolder, lIgnitionLanguage + ".json");
        if (!string.Equals(lIgnitionLanguage, "en", StringComparison.OrdinalIgnoreCase) && File.Exists(lIgnitionPath))
        {
            foreach ((string lIgnitionKey, string lIgnitionValue) in LIgnitionPhraseRead(lIgnitionPath))
            {
                lIgnitionDictionary.Remove(lIgnitionKey);
                lIgnitionDictionary.Add(lIgnitionKey, lIgnitionValue);
            }
        }
        return lIgnitionKey => LIgnitionTokenPattern.Replace(
            lIgnitionDictionary.GetValueOrDefault(lIgnitionKey, lIgnitionKey),
            lIgnitionToken => lIgnitionDictionary.GetValueOrDefault(
                lIgnitionToken.Value.Trim('{', '}'), lIgnitionToken.Value));
    }

    public static Func<string, string?> LIgnitionFaultRead(string? lIgnitionChoice = null)
    {
        string lIgnitionFolder = Path.Combine(LIgnitionPathRead("localization"), "FFmpeg-error");
        Dictionary<string, string> lIgnitionDictionary = LIgnitionPhraseRead(Path.Combine(lIgnitionFolder, "en.json"));
        string lIgnitionLanguage = string.IsNullOrWhiteSpace(lIgnitionChoice)
            ? CultureInfo.CurrentUICulture.TwoLetterISOLanguageName
            : lIgnitionChoice.Trim();
        string lIgnitionPath = Path.Combine(lIgnitionFolder, lIgnitionLanguage + ".json");
        if (!string.Equals(lIgnitionLanguage, "en", StringComparison.OrdinalIgnoreCase) && File.Exists(lIgnitionPath))
        {
            foreach ((string lIgnitionKey, string lIgnitionValue) in LIgnitionPhraseRead(lIgnitionPath))
            {
                lIgnitionDictionary.Remove(lIgnitionKey);
                lIgnitionDictionary.Add(lIgnitionKey, lIgnitionValue);
            }
        }
        return lIgnitionKey => lIgnitionDictionary.TryGetValue(lIgnitionKey, out string? lIgnitionValue)
            ? lIgnitionValue : null;
    }
}

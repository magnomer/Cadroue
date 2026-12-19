using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.Json.Serialization.Metadata;

namespace Cadroue.Capsule;

internal static class LCellarSheet
{
    private static readonly JsonDerivedType[] LCellarSheetKinds =
    [
        new(typeof(LCellarPlacement), "Placement"),
        new(typeof(LCellarFlow), "Flow"),
        new(typeof(LCellarFloat), "Float"),
        new(typeof(LCellarShelf), "Shelf"),
        new(typeof(LCellarCompletion), "Completion"),
        new(typeof(LCellarPane), "Pane"),
    ];

    private static readonly JsonSerializerOptions LCellarSheetOptions = new()
    {
        WriteIndented = true,
        Converters = { new JsonStringEnumConverter(null, false) },
        TypeInfoResolver = new DefaultJsonTypeInfoResolver { Modifiers = { LCellarSheetAdjust } },
    };

    private static void LCellarSheetAdjust(JsonTypeInfo lCellarInfo)
    {
        if (lCellarInfo.Type != typeof(LCellarEntry))
        {
            return;
        }

        lCellarInfo.PolymorphismOptions = new();
        foreach (JsonDerivedType lCellarKind in LCellarSheetKinds)
        {
            lCellarInfo.PolymorphismOptions.DerivedTypes.Add(lCellarKind);
        }
    }

    internal static List<LCellarEntry>? LCellarSheetParse(string lCellarContent)
    {
        if (lCellarContent.Length == 0)
        {
            return [];
        }

        try
        {
            List<LCellarEntry>? lCellarEntries =
                JsonSerializer.Deserialize<List<LCellarEntry>>(lCellarContent, LCellarSheetOptions);
            return lCellarEntries is not null && lCellarEntries.All(LCellarGuard.LCellarGuardCheck)
                ? lCellarEntries
                : null;
        }
        catch (JsonException)
        {
            return null;
        }
        catch (NotSupportedException)
        {
            return null;
        }
    }

    internal static string LCellarSheetFormat(IReadOnlyList<LCellarEntry> lCellarEntries) =>
        JsonSerializer.Serialize(lCellarEntries, LCellarSheetOptions);
}

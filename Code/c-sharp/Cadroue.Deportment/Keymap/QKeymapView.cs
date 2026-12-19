using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QKeymapView
{
    private static readonly IReadOnlyDictionary<string, string> QKeymapKeyTable =
        new Dictionary<string, string>(StringComparer.Ordinal)
        {
            ["A"] = "A",
            ["B"] = "B",
            ["C"] = "C",
            ["D"] = "D",
            ["E"] = "E",
            ["F"] = "F",
            ["G"] = "G",
            ["H"] = "H",
            ["I"] = "I",
            ["J"] = "J",
            ["K"] = "K",
            ["L"] = "L",
            ["M"] = "M",
            ["N"] = "N",
            ["O"] = "O",
            ["P"] = "P",
            ["Q"] = "Q",
            ["R"] = "R",
            ["S"] = "S",
            ["T"] = "T",
            ["U"] = "U",
            ["V"] = "V",
            ["W"] = "W",
            ["X"] = "X",
            ["Y"] = "Y",
            ["Z"] = "Z",
            ["D0"] = "0",
            ["D1"] = "1",
            ["D2"] = "2",
            ["D3"] = "3",
            ["D4"] = "4",
            ["D5"] = "5",
            ["D6"] = "6",
            ["D7"] = "7",
            ["D8"] = "8",
            ["D9"] = "9",
            ["F1"] = "F1",
            ["F2"] = "F2",
            ["F3"] = "F3",
            ["F4"] = "F4",
            ["F5"] = "F5",
            ["F6"] = "F6",
            ["F7"] = "F7",
            ["F8"] = "F8",
            ["F9"] = "F9",
            ["F10"] = "F10",
            ["F11"] = "F11",
            ["F12"] = "F12",
            ["F13"] = "F13",
            ["F14"] = "F14",
            ["F15"] = "F15",
            ["F16"] = "F16",
            ["F17"] = "F17",
            ["F18"] = "F18",
            ["F19"] = "F19",
            ["F20"] = "F20",
            ["F21"] = "F21",
            ["F22"] = "F22",
            ["F23"] = "F23",
            ["F24"] = "F24",
            ["NumPad0"] = "Num0",
            ["NumPad1"] = "Num1",
            ["NumPad2"] = "Num2",
            ["NumPad3"] = "Num3",
            ["NumPad4"] = "Num4",
            ["NumPad5"] = "Num5",
            ["NumPad6"] = "Num6",
            ["NumPad7"] = "Num7",
            ["NumPad8"] = "Num8",
            ["NumPad9"] = "Num9",
            ["Space"] = "Space",
            ["Tab"] = "Tab",
            ["Back"] = "Backspace",
            ["Delete"] = "Delete",
            ["Insert"] = "Insert",
            ["Home"] = "Home",
            ["End"] = "End",
            ["PageUp"] = "PageUp",
            ["Prior"] = "PageUp",
            ["PageDown"] = "PageDown",
            ["Next"] = "PageDown",
            ["Left"] = "Left",
            ["Right"] = "Right",
            ["Up"] = "Up",
            ["Down"] = "Down",
            ["OemQuestion"] = "/",
            ["Oem2"] = "/",
            ["Divide"] = "/",
            ["OemComma"] = ",",
            ["OemPeriod"] = ".",
            ["OemMinus"] = "-",
            ["Subtract"] = "-",
            ["OemPlus"] = "+",
            ["Add"] = "+",
            ["Multiply"] = "Num*",
            ["Decimal"] = "Num.",
            ["OemTilde"] = "`",
            ["Oem3"] = "`",
            ["OemOpenBrackets"] = "[",
            ["Oem4"] = "[",
            ["OemCloseBrackets"] = "]",
            ["Oem6"] = "]",
            ["OemPipe"] = "\\",
            ["Oem5"] = "\\",
            ["OemBackslash"] = "\\",
            ["Oem102"] = "\\",
            ["OemSemicolon"] = ";",
            ["Oem1"] = ";",
            ["OemQuotes"] = "'",
            ["Oem7"] = "'",
        };

    private static readonly IReadOnlyDictionary<LConcordanceCommand, (string Phrase, string Fallback)>
        QKeymapActionTable = new Dictionary<LConcordanceCommand, (string, string)>
        {
            [LConcordanceCommand.LConcordanceGuideAction] = ("Chrome.Shortcuts.Show", "Show shortcuts"),
            [LConcordanceCommand.LConcordanceToggleAction] = ("Chrome.Shortcuts.PlayPause", "Play / Pause"),
            [LConcordanceCommand.LConcordanceClearanceAction] = ("Chrome.Shortcuts.UnloadAll", "Unload all tabs"),
            [LConcordanceCommand.LConcordanceReversalAction] = ("Chrome.Shortcuts.Undo", "Undo"),
            [LConcordanceCommand.LConcordanceRestorationAction] = ("Chrome.Shortcuts.Redo", "Redo"),
            [LConcordanceCommand.LConcordanceReleaseAction] = ("Chrome.Shortcuts.Unload", "Unload current tab"),
            [LConcordanceCommand.LConcordanceEnlargementAction] = ("Chrome.Shortcuts.ZoomIn", "Zoom in timeline"),
            [LConcordanceCommand.LConcordanceReductionAction] = ("Chrome.Shortcuts.ZoomOut", "Zoom out timeline"),
            [LConcordanceCommand.LConcordancePreviousAction] =
                ("Chrome.Shortcuts.KeyframePrevious", "Previous keyframe"),
            [LConcordanceCommand.LConcordanceNearestAction] = ("Chrome.Shortcuts.KeyframeNearest", "Nearest keyframe"),
            [LConcordanceCommand.LConcordanceNextAction] = ("Chrome.Shortcuts.KeyframeNext", "Next keyframe"),
            [LConcordanceCommand.LConcordanceAdditionAction] = ("Chrome.Shortcuts.SectionAdd", "Add section"),
            [LConcordanceCommand.LConcordanceOriginAction] = ("Chrome.Shortcuts.SectionStart", "Set section start"),
            [LConcordanceCommand.LConcordanceDivisionAction] = ("Chrome.Shortcuts.SectionSplit", "Split section"),
            [LConcordanceCommand.LConcordanceEndAction] = ("Chrome.Shortcuts.SectionEnd", "Set section end"),
            [LConcordanceCommand.LConcordanceDeletionAction] =
                ("Chrome.Shortcuts.SectionDelete", "Delete selected section"),
            [LConcordanceCommand.LConcordanceTitleAction] =
                ("Chrome.Shortcuts.SectionRename", "Rename selected section"),
        };

    internal static string QKeymapKeyResolve(string qKeymapKey, string qKeymapSystemKey) =>
        string.Equals(qKeymapKey, "System", StringComparison.Ordinal) ? qKeymapSystemKey : qKeymapKey;

    internal static string QKeymapGestureFormat(string qKeymapKey, string qKeymapModifiers)
    {
        if (!QKeymapKeyTable.TryGetValue(qKeymapKey, out string? qKeymapName) || string.IsNullOrEmpty(qKeymapName))
        {
            return string.Empty;
        }

        string qKeymapPrefix = string.Empty;
        if (qKeymapModifiers.Contains("Control", StringComparison.Ordinal)) { qKeymapPrefix += "Ctrl+"; }
        if (qKeymapModifiers.Contains("Alt", StringComparison.Ordinal)) { qKeymapPrefix += "Alt+"; }
        if (qKeymapModifiers.Contains("Shift", StringComparison.Ordinal)) { qKeymapPrefix += "Shift+"; }
        if (qKeymapModifiers.Contains("Windows", StringComparison.Ordinal)) { qKeymapPrefix += "Win+"; }
        return qKeymapPrefix + qKeymapName;
    }

    internal static string? QKeymapActionRead(
        LConcordanceCommand lKeymapCommand, Func<string, string> qKeymapPhrase) =>
        QKeymapActionTable.TryGetValue(lKeymapCommand, out (string Phrase, string Fallback) lKeymapItem)
            ? QKeymapPhraseRead(qKeymapPhrase, lKeymapItem.Phrase, lKeymapItem.Fallback)
            : null;

    internal static QKeymapRow QKeymapRowCreate(
        LConcordanceBinding lKeymapEntry, string lKeymapLabel, Func<string, string> qKeymapPhrase) =>
        new(
            lKeymapEntry.LConcordanceCommand,
            lKeymapLabel,
            lKeymapEntry.LConcordanceGesture,
            QKeymapRowFormat(lKeymapEntry.LConcordanceGesture, string.Empty, false, qKeymapPhrase));

    internal static void QKeymapRowSync(
        ObservableCollection<QKeymapRow> qKeymapCollection,
        LConcordanceBinding lKeymapEntry,
        Func<string, string> qKeymapPhrase)
    {
        foreach (QKeymapRow lKeymapItem in qKeymapCollection)
        {
            if (lKeymapItem.QKeymapRowAction != lKeymapEntry.LConcordanceCommand) { continue; }
            lKeymapItem.QKeymapRowGesture = lKeymapEntry.LConcordanceGesture;
            lKeymapItem.QKeymapRowCandidate = string.Empty;
            lKeymapItem.QKeymapRowCaption = QKeymapRowFormat(
                lKeymapEntry.LConcordanceGesture, string.Empty, false, qKeymapPhrase);
            return;
        }
    }

    internal static string QKeymapRowFormat(
        string lKeymapGesture, string lKeymapCandidate, bool lKeymapState, Func<string, string> qKeymapPhrase) =>
        lKeymapState
            ? (lKeymapCandidate.Length > 0
                ? lKeymapCandidate
                : QKeymapPhraseRead(qKeymapPhrase, "Chrome.Shortcuts.Capture", "Press shortcut..."))
            : (lKeymapGesture.Length > 0
                ? lKeymapGesture
                : QKeymapPhraseRead(qKeymapPhrase, "Chrome.Shortcuts.Unassigned", "Unassigned"));

    internal static string QKeymapFaultRead(string? lKeymapDetail, Func<string, string> qKeymapPhrase) =>
        string.IsNullOrWhiteSpace(lKeymapDetail)
            ? QKeymapPhraseRead(qKeymapPhrase, "Options.Save.FailedTitle", "Settings not saved")
            : lKeymapDetail;

    internal static string QKeymapPhraseRead(
        Func<string, string> qKeymapPhrase, string lKeymapKey, string lKeymapFallback)
    {
        string lKeymapCaption = qKeymapPhrase(lKeymapKey);
        return string.IsNullOrEmpty(lKeymapCaption) || lKeymapCaption == lKeymapKey ? lKeymapFallback : lKeymapCaption;
    }
}

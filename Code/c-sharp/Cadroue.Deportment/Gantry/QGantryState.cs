using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QGantryState
{
    private Guid? _qGantryHighlight;
    private Guid? _qGantryDragTab;
    private double _qGantryDragFade = 1.0;

    internal ObservableCollection<QGantryTab> QGantryTabList { get; } = [];

    internal void QGantryStateClear()
    {
        QGantryTabList.Clear();
        (_qGantryHighlight, _qGantryDragTab, _qGantryDragFade) = (null, null, 1.0);
    }

    internal void QGantryTabSync(
        LQuireTitle[] qGantryTitles,
        Func<string, string> qGantryPhrase,
        Guid? qGantryEditTab)
    {
        Dictionary<Guid, QGantryTab> qGantryMap = [];
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            _ = qGantryMap.TryAdd(qGantryRow.QGantryTabId, qGantryRow);
        }

        int qGantryIndex = 0;
        string qGantryClosePrefix = qGantryPhrase("Terms.Close");
        string qGantryChosenStatus = qGantryPhrase("Tab.Chosen");

        foreach (LQuireTitle qGantryTab in qGantryTitles)
        {
            Guid qGantryId = qGantryTab.LQuireIdentity;
            if (!qGantryMap.TryGetValue(qGantryId, out QGantryTab? qGantryRow))
            {
                qGantryRow = new QGantryTab { QGantryTabId = qGantryId };
            }

            bool qGantryChoice = qGantryTab.LQuireSelection;
            string qGantryCaption = QGantryTitleRead(qGantryTab, qGantryPhrase);
            qGantryRow.QGantryTabCaption = qGantryCaption;
            qGantryRow.QGantryTabName = qGantryTab.LQuireNamePresence ? qGantryTab.LQuireName : string.Empty;
            qGantryRow.QGantryTabIcon = QGantryFigureRead(qGantryTab.LQuireKind);
            qGantryRow.QGantryTabSelection = qGantryChoice;
            qGantryRow.QGantryTabStatus = qGantryChoice ? qGantryChosenStatus : string.Empty;
            qGantryRow.QGantryTabRemoval = qGantryClosePrefix + " " + qGantryCaption;
            qGantryRow.QGantryTabHighlight = _qGantryHighlight == qGantryId;
            qGantryRow.QGantryTabEditing = qGantryEditTab == qGantryId;
            qGantryRow.QGantryTabFade = _qGantryDragTab == qGantryId ? _qGantryDragFade : 1.0;

            int qGantryCurrent = QGantryTabList.IndexOf(qGantryRow);
            if (qGantryCurrent < 0)
            {
                QGantryTabList.Insert(qGantryIndex, qGantryRow);
            }
            else if (qGantryCurrent != qGantryIndex)
            {
                QGantryTabList.Move(qGantryCurrent, qGantryIndex);
            }

            qGantryIndex++;
        }

        while (QGantryTabList.Count > qGantryIndex)
        {
            QGantryTabList.RemoveAt(QGantryTabList.Count - 1);
        }

        QGantryDividerUpdate();
    }

    internal void QGantryHoverSet(Guid? qGantryTabId)
    {
        if (_qGantryHighlight == qGantryTabId)
        {
            return;
        }

        _qGantryHighlight = qGantryTabId;
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            qGantryRow.QGantryTabHighlight = qGantryRow.QGantryTabId == _qGantryHighlight;
        }

        QGantryDividerUpdate();
    }

    internal void QGantryHoverClear(Guid? qGantryTabId)
    {
        if (qGantryTabId is null || _qGantryHighlight == qGantryTabId)
        {
            QGantryHoverSet(null);
        }
    }

    internal void QGantryDragApply(Guid? qGantryTabId, double qGantryFade)
    {
        _qGantryDragTab = qGantryTabId;
        _qGantryDragFade = qGantryFade;
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            qGantryRow.QGantryTabFade = qGantryRow.QGantryTabId == _qGantryDragTab ? _qGantryDragFade : 1.0;
        }
    }

    internal int QGantryIndexFind(Guid qGantryId)
    {
        int qGantryCursor = 0;
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            if (qGantryRow.QGantryTabId == qGantryId) { return qGantryCursor; }
            qGantryCursor++;
        }

        return -1;
    }

    internal static string QGantryTitleRead(LQuireTitle qGantryTab, Func<string, string> qGantryPhrase)
    {
        string qGantryCaption = qGantryTab.LQuireNamePresence
            ? qGantryTab.LQuireName
            : QGantryCaptionRead(qGantryTab.LQuireKind, qGantryPhrase);
        return qGantryTab.LQuireOrdinalPresence
            ? string.Format(qGantryPhrase("Tab.Numbered"), qGantryCaption, qGantryTab.LQuireOrdinal)
            : qGantryCaption;
    }

    internal static string QGantryFigureRead(LQuireKind qGantryKind) => qGantryKind switch
    {
        LQuireKind.LQuireKindDivision => "Split",
        LQuireKind.LQuireKindEdit => "Edit",
        LQuireKind.LQuireKindFix => "Fix",
        LQuireKind.LQuireKindAudio => "Audio",
        LQuireKind.LQuireKindConversion => "Convert",
        LQuireKind.LQuireKindMerger => "Merge",
        LQuireKind.LQuireKindChannel => "Triage",
        _ => "Batch",
    };

    internal static string QGantryCaptionRead(LQuireKind qGantryKind, Func<string, string> qGantryPhrase) =>
        qGantryPhrase(qGantryKind switch
        {
            LQuireKind.LQuireKindDivision => "Tab.Split",
            LQuireKind.LQuireKindEdit => "Tab.Edit",
            LQuireKind.LQuireKindFix => "Tab.Fix",
            LQuireKind.LQuireKindAudio => "Tab.Audio",
            LQuireKind.LQuireKindConversion => "Tab.Convert",
            LQuireKind.LQuireKindMerger => "Tab.Merge",
            LQuireKind.LQuireKindChannel => "Tab.Funnel",
            _ => "Tab.Worklist",
        });

    private void QGantryDividerUpdate()
    {
        int qGantryActiveIndex = -1;
        int qGantryHoverIndex = -1;
        int qGantryCursor = 0;
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            if (qGantryRow.QGantryTabSelection)
            {
                qGantryActiveIndex = qGantryCursor;
            }

            if (_qGantryHighlight is { } qGantryId && qGantryRow.QGantryTabId == qGantryId)
            {
                qGantryHoverIndex = qGantryCursor;
            }

            qGantryCursor++;
        }

        int qGantryEnd = QGantryTabList.Count - 1;
        qGantryCursor = 0;
        foreach (QGantryTab qGantryRow in QGantryTabList)
        {
            bool qGantrySuppression = qGantryCursor == qGantryEnd
                || (qGantryActiveIndex >= 0
                    && (qGantryCursor == qGantryActiveIndex || qGantryCursor == qGantryActiveIndex - 1))
                || (qGantryHoverIndex >= 0
                    && (qGantryCursor == qGantryHoverIndex || qGantryCursor == qGantryHoverIndex - 1));
            qGantryRow.QGantryTabDivider = !qGantrySuppression;
            qGantryCursor++;
        }
    }
}

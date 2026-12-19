using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QPresetPanel
{
    internal static void QPresetCaptionApply(QPresetEntrance qPresetEntrance, Func<string, string> qPresetWord)
    {
        (qPresetEntrance.QPresetTitle, qPresetEntrance.QPresetCreateCaption,
            qPresetEntrance.QPresetDeleteCaption, qPresetEntrance.QPresetConfigureCaption) = (
            qPresetWord("Terms.Export"), qPresetWord("ExportPreset.AddTooltip"),
            qPresetWord("ExportPreset.DeleteTooltip"), qPresetWord("ExportPreset.SettingsTooltip"));
        (qPresetEntrance.QPresetExportCaption, qPresetEntrance.QPresetImportCaption,
            qPresetEntrance.QPresetAcceptCaption, qPresetEntrance.QPresetRevertCaption) = (
            qPresetWord("ExportPreset.ExportTooltip"), qPresetWord("ExportPreset.ImportTooltip"),
            qPresetWord("ExportPreset.ApplyTooltip"), qPresetWord("ExportPreset.DiscardTooltip"));
        (qPresetEntrance.QPresetSummaryCaption, qPresetEntrance.QPresetWrapperCaption,
            qPresetEntrance.QPresetPictureCaption, qPresetEntrance.QPresetSoundCaption) = (
            qPresetWord("ExportSummary.Header.Summary"), qPresetWord("Roster.Field.Container"),
            qPresetWord("ExportSummary.Video"), qPresetWord("ExportSummary.Audio"));
        (qPresetEntrance.QPresetDestinationCaption, qPresetEntrance.QPresetTrackCaption,
            qPresetEntrance.QPresetResetCaption, qPresetEntrance.QPresetResetTip, qPresetEntrance.QPresetTrackHint) = (
            qPresetWord("Roster.Section.Output"), qPresetWord("ExportPreset.Track.Caption"),
            qPresetWord("ExportPreset.Track.Reset"), qPresetWord("ExportPreset.Track.ResetTip"),
            qPresetWord("ExportPreset.Track.Hint"));
    }

    internal static void QPresetSummaryApply(
        QPresetEntrance qPresetEntrance, LFormularyView? qPresetCatalogue,
        bool qPresetReadiness, Func<string, string> qPresetWord, string qPresetNotice = "")
    {
        qPresetEntrance.QPresetNotice = qPresetCatalogue?.LFormularyBlockage == true
            ? qPresetWord("ExportPreset.Refusal.Blockage") : qPresetNotice;
        LFormularySummary? qPresetSummary = qPresetCatalogue?.LFormularySummary;
        (qPresetEntrance.QPresetWrapper, qPresetEntrance.QPresetPicture,
            qPresetEntrance.QPresetSound, qPresetEntrance.QPresetDestination) = (
            qPresetSummary?.LFormularyContainer ?? string.Empty,
            qPresetSummary?.LFormularyVideo ?? string.Empty, qPresetSummary?.LFormularyAudio ?? string.Empty,
            qPresetSummary?.LFormularyOutput ?? string.Empty);
        bool qPresetChoice = qPresetReadiness && qPresetCatalogue is not null;
        bool qPresetPermission = qPresetChoice && qPresetCatalogue?.LFormularyBlockage == false;
        (qPresetEntrance.QPresetCreateAccess, qPresetEntrance.QPresetImportAccess,
            qPresetEntrance.QPresetExportAccess, qPresetEntrance.QPresetConfigureAccess) = (
            qPresetPermission, qPresetPermission, qPresetChoice, qPresetChoice);
    }

    internal static Cadroue.Capsule.LRoverSheet QPresetSheetBuild(
        bool qPresetDirection, Func<string, string> qPresetWord, string qPresetName, string qPresetExtension) =>
        new(qPresetDirection ? Cadroue.Capsule.LRoverKind.LRoverKindDestination
                : Cadroue.Capsule.LRoverKind.LRoverKindFile,
            qPresetWord(qPresetDirection ? "Terms.Export" : "Terms.Import"),
            qPresetWord("ExportPreset.Dialog.Filter"), string.Empty, qPresetName, qPresetExtension);

    internal static void QPresetCollapseToggle(
        ObservableCollection<QPresetEntry> qPresetEntryList,
        Dictionary<string, bool> qPresetCollapseMap,
        string qPresetKey)
    {
        bool qPresetCurrent = qPresetEntryList.OfType<QPresetGroup>()
            .FirstOrDefault(qPresetItem => qPresetItem.QPresetGroupKey == qPresetKey)?.QPresetGroupCollapse ?? false;
        _ = qPresetCollapseMap.Remove(qPresetKey);
        qPresetCollapseMap.Add(qPresetKey, !qPresetCurrent);
    }

    internal static bool QPresetAbilityCheck(LFormularyPreset qPreset, LFormularyAbility qPresetAbility) =>
        qPreset.LFormularyAbilities.Contains(qPresetAbility);

    internal static bool QPresetCatalogueLoad(
        LFormularyView qPresetCatalogue,
        LQuireKind? qPresetKind,
        IReadOnlyDictionary<string, bool> qPresetCollapseMap,
        ObservableCollection<QPresetEntry> qPresetEntryList,
        List<ulong> qPresetOrder,
        Func<string, string> qPresetWord)
    {
        bool qPresetDeletion = false;
        foreach (LFormularyGroup qPresetGroup in qPresetCatalogue.LFormularyGroups)
        {
            string qPresetKey = $"{qPresetGroup.LFormularyOrigin}:{qPresetGroup.LFormularyName}";
            bool qPresetNativeState = qPresetGroup.LFormularyOrigin == LFormularyOrigin.LFormularyNativeOrigin;
            bool qPresetCollapse = qPresetCollapseMap.TryGetValue(qPresetKey, out bool qPresetStoredState)
                ? qPresetStoredState
                : qPresetNativeState;
            qPresetEntryList.Add(QPresetGroupBuild(qPresetGroup, qPresetKey, qPresetCollapse, qPresetWord));
            foreach (LFormularyPreset qPreset in qPresetGroup.LFormularyPresets)
            {
                if (qPreset.LFormularyOrigin == LFormularyOrigin.LFormularyOriginUser)
                {
                    qPresetOrder.Add(qPreset.LFormularyIdentifier);
                }

                bool qPresetSelection = qPreset.LFormularyIdentifier == qPresetCatalogue.LFormularyIdentifier;
                if (qPresetSelection)
                {
                    qPresetDeletion = QPresetAbilityCheck(qPreset, LFormularyAbility.LFormularyAbilityDeletion);
                }

                if (!qPresetCollapse)
                {
                    qPresetEntryList.Add(QPresetRowBuild(qPreset, qPresetSelection, qPresetKind, qPresetWord));
                }
            }
        }
        return qPresetDeletion;
    }

    internal static int QPresetRowFind(ObservableCollection<QPresetEntry> qPresetEntryList, ulong qPresetId)
    {
        int qPresetIndex = 0;
        foreach (QPresetEntry qPresetEntry in qPresetEntryList)
        {
            if (qPresetEntry is QPresetRow qPresetRow && qPresetRow.QPresetRowId == qPresetId)
            {
                return qPresetIndex;
            }

            qPresetIndex++;
        }

        return -1;
    }

    internal static int QPresetTargetResolve(
        ObservableCollection<QPresetEntry> qPresetEntryList, int qPresetSourceIndex, int qPresetSlot) =>
        qPresetEntryList
            .Where((_, qPresetIndex) => qPresetIndex != qPresetSourceIndex)
            .Take(qPresetSlot)
            .OfType<QPresetRow>()
            .Count(qPresetRow => qPresetRow.QPresetRowUser);

    internal static void QPresetTargetShow(
        ObservableCollection<QPresetEntry> qPresetEntryList, int qPresetSourceIndex, int qPresetSlot)
    {
        QPresetTargetClear(qPresetEntryList);
        if (qPresetEntryList.ElementAtOrDefault(qPresetSourceIndex) is not QPresetRow qPresetSource) { return; }
        int qPresetPosition = QPresetTargetResolve(qPresetEntryList, qPresetSourceIndex, qPresetSlot);
        List<QPresetRow> qPresetList = qPresetEntryList.OfType<QPresetRow>()
            .Where(qPresetRow => qPresetRow.QPresetRowUser && qPresetRow.QPresetRowId != qPresetSource.QPresetRowId)
            .ToList();
        QPresetRow? qPresetAnchor = qPresetList.ElementAtOrDefault(qPresetPosition) ?? qPresetList.LastOrDefault();
        if (qPresetAnchor is not null)
        {
            qPresetAnchor.QPresetRowMarker = qPresetPosition == qPresetList.Count ? 2 : 1;
        }
    }

    internal static void QPresetTargetClear(ObservableCollection<QPresetEntry> qPresetEntryList)
    {
        foreach (QPresetRow qPresetRow in qPresetEntryList.OfType<QPresetRow>())
        {
            qPresetRow.QPresetRowMarker = 0;
        }
    }

    internal static ulong[] QPresetEligibilityRead(
        ObservableCollection<QPresetEntry> qPresetEntryList, int qPresetTotal)
    {
        List<ulong> qPresetList = qPresetEntryList.OfType<QPresetRow>()
            .Where(qPresetRow => qPresetRow.QPresetRowUser && qPresetRow.QPresetRowPlacement)
            .Select(qPresetRow => qPresetRow.QPresetRowId).ToList();
        return qPresetList.Count == qPresetTotal ? [] : qPresetList.ToArray();
    }

    internal static QPresetGroup QPresetGroupBuild(
        LFormularyGroup qPresetGroup, string qPresetKey, bool qPresetCollapse, Func<string, string> qPresetWord)
    {
        bool qPresetNativeState = qPresetGroup.LFormularyOrigin == LFormularyOrigin.LFormularyNativeOrigin;
        string qPresetLabel = qPresetGroup.LFormularyNamePresence
            ? qPresetGroup.LFormularyName
            : qPresetWord(qPresetNativeState ? "ExportPreset.Group.Native" : "ExportPreset.Group.User");
        string qPresetTip = qPresetWord(
            qPresetCollapse ? "ExportPreset.Group.Expand" : "ExportPreset.Group.Collapse");
        return new QPresetGroup
        {
            QPresetGroupKey = qPresetKey,
            QPresetGroupLabel = qPresetLabel,
            QPresetGroupCollapse = qPresetCollapse,
            QPresetGroupTip = qPresetTip,
        };
    }

    internal static QPresetRow QPresetRowBuild(
        LFormularyPreset qPreset, bool qPresetSelection, LQuireKind? qPresetKind, Func<string, string> qPresetWord)
    {
        bool qPresetUser = qPreset.LFormularyOrigin == LFormularyOrigin.LFormularyOriginUser;
        bool qPresetAccess = !qPreset.LFormularyHindrancePresence;
        string qPresetLabel = qPreset.LFormularyLabel.Length > 0 ? qPreset.LFormularyLabel : qPreset.LFormularyName;
        if (qPreset.LFormularyModification)
        {
            qPresetLabel = string.Format(qPresetWord("ExportPreset.Modified"), qPresetLabel);
        }

        if (!qPreset.LFormularySupport)
        {
            qPresetLabel = $"{qPresetLabel} {qPresetWord("ExportPreset.Incompatible")}";
        }

        return new QPresetRow
        {
            QPresetRowId = qPreset.LFormularyIdentifier,
            QPresetRowName = qPreset.LFormularyName,
            QPresetRowLabel = qPresetLabel,
            QPresetRowTip = qPreset.LFormularySupport
                ? null
                : qPresetWord(qPresetKind == LQuireKind.LQuireKindEdit
                    ? "ExportPreset.DisabledTooltip"
                    : "ExportPreset.AudioTooltip"),
            QPresetRowBadge = qPresetWord("ExportPreset.Native"),
            QPresetRowOrigin = qPreset.LFormularyOrigin == LFormularyOrigin.LFormularyNativeOrigin,
            QPresetRowUser = qPresetUser,
            QPresetRowNaming = qPresetAccess
                && QPresetAbilityCheck(qPreset, LFormularyAbility.LFormularyAbilityNaming),
            QPresetRowPlacement = qPresetUser && qPresetAccess
                && QPresetAbilityCheck(qPreset, LFormularyAbility.LFormularyAbilityPlacement),
            QPresetRowSelection = qPresetSelection,
            QPresetRowSupport = qPreset.LFormularySupport,
            QPresetRowModification = qPreset.LFormularyModification,
            QPresetRowAcceptance = QPresetAbilityCheck(qPreset, LFormularyAbility.LFormularyAbilityAcceptance),
            QPresetRowReversion = QPresetAbilityCheck(qPreset, LFormularyAbility.LFormularyAbilityReversion),
        };
    }

    internal static string QPresetRefusalRead(
        Func<string, string> qPresetWord, LFormularyVerdict qPresetVerdict, string qPresetDetail) =>
        qPresetVerdict == LFormularyVerdict.LFormularyRefusalMalformation ? qPresetWord("ExportPreset.Error.Invalid") :
        qPresetDetail.Length > 0 ? qPresetDetail : qPresetWord("ExportPreset.Refusal." + (qPresetVerdict switch
        {
            LFormularyVerdict.LFormularyReasonAbsence or LFormularyVerdict.LFormularyRefusalAbsence => "Absence",
            LFormularyVerdict.LFormularyReasonFixity => "Native",
            LFormularyVerdict.LFormularyReasonSelection => "Unselected",
            LFormularyVerdict.LFormularyReasonEmptiness or LFormularyVerdict.LFormularyRefusalEmptiness => "Emptiness",
            LFormularyVerdict.LFormularyReasonCollision or LFormularyVerdict.LFormularyRefusalCollision => "Collision",
            LFormularyVerdict.LFormularyReasonOrigin => "Outside",
            LFormularyVerdict.LFormularyReasonOrder => "Order",
            LFormularyVerdict.LFormularyRefusalPort => "Port",
            LFormularyVerdict.LFormularyRefusalBlockage => "Blockage",
            _ => "Other",
        }));
}

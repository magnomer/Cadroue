using System.Globalization;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnStrip
{
    internal static void QKilnCaretAttach(
        object? lKilnContext, Action lKilnFocus, Action<Func<double, double>> lKilnRailOffset)
    {
        if (lKilnContext is QKilnEntrance lKilnTarget)
        { (lKilnTarget.QKilnFocus, lKilnTarget.QKilnRailOffset) = (lKilnFocus, lKilnRailOffset); }
    }

    internal static void QKilnCaretDetach(object? lKilnContext)
    {
        if (lKilnContext is QKilnEntrance lKilnTarget)
        { (lKilnTarget.QKilnFocus, lKilnTarget.QKilnRailOffset) = (null, null); }
    }

    internal static void QKilnCaretReset(QKilnEntrance qKilnEntrance) =>
        (qKilnEntrance.QKilnCaret, qKilnEntrance.QKilnAnchor, qKilnEntrance.QKilnPatternEdit,
            qKilnEntrance.QKilnFocus, qKilnEntrance.QKilnRailOffset) =
        (-1, -1, false, null, null);

    internal static void QKilnPartUpdate(QKilnEntrance qKilnEntrance, string lKilnPattern)
    {
        List<QKilnPart> lKilnParts = QKilnSpan.QKilnSpanParse(lKilnPattern, qKilnEntrance.QKilnWord);
        int lKilnCaret = QKilnSpan.QKilnCaretResolve(
            lKilnParts, qKilnEntrance.QKilnCaret < 0 ? lKilnPattern.Length : qKilnEntrance.QKilnCaret,
            lKilnPattern.Length);
        int lKilnAnchor = QKilnSpan.QKilnCaretResolve(
            lKilnParts, qKilnEntrance.QKilnAnchor < 0 ? lKilnCaret : qKilnEntrance.QKilnAnchor, lKilnPattern.Length);
        (qKilnEntrance.QKilnCaret, qKilnEntrance.QKilnAnchor) = (lKilnCaret, lKilnAnchor);
        _ = QKilnPanel.QKilnCollectionSync(
            qKilnEntrance.QKilnPartList,
            QKilnSpan.QKilnPartBuild(lKilnParts, lKilnPattern, lKilnCaret, lKilnAnchor));
        double lKilnRatio = lKilnPattern.Length > 0 ? (double)lKilnCaret / lKilnPattern.Length : 0;
        qKilnEntrance.QKilnRailOffset?.Invoke(lKilnWidth => lKilnRatio * lKilnWidth);
    }

    internal static void QKilnBoxApply(object? lKilnContext, Action lKilnFocus, Action lKilnStamp)
    {
        if (lKilnContext is not QKilnEntrance lKilnTarget) { return; }
        int lKilnEnd = lKilnTarget.QKilnPattern.Length;
        (lKilnTarget.QKilnCaret, lKilnTarget.QKilnAnchor) = (lKilnEnd, lKilnEnd);
        lKilnTarget.QKilnPartUpdate();
        lKilnFocus();
        lKilnStamp();
    }

    internal static void QKilnPartApply(QKilnEntrance qKilnEntrance, object? lKilnItem, bool lKilnDirection)
    {
        if (lKilnItem is not QKilnPart lKilnPart || lKilnPart.QKilnPartKind == QKilnPartKind.QKilnPartCaret)
        {
            qKilnEntrance.QKilnFocus?.Invoke();
            return;
        }

        int lKilnOffset = lKilnDirection ? lKilnPart.QKilnPartEnd : lKilnPart.QKilnPartHead;
        (qKilnEntrance.QKilnCaret, qKilnEntrance.QKilnAnchor) = (lKilnOffset, lKilnOffset);
        qKilnEntrance.QKilnPartUpdate();
        qKilnEntrance.QKilnFocus?.Invoke();
    }

    internal static bool QKilnTokenApply(QKilnEntrance qKilnEntrance, string lKilnToken, string? lKilnCount)
    {
        uint lKilnNumber = 0;
        if (lKilnCount is not null && (!uint.TryParse(lKilnCount.Trim(), out lKilnNumber) || lKilnNumber == 0))
        { return false; }

        string lKilnBody = lKilnCount is not null
            ? $"{{{lKilnToken}: {lKilnNumber.ToString(CultureInfo.InvariantCulture)}}}"
            : $"{{{lKilnToken}}}";
        QKilnSpanInsert(qKilnEntrance, lKilnBody);
        qKilnEntrance.QKilnFocus?.Invoke();
        return true;
    }

    internal static void QKilnKeyHandle(
        object? lKilnContext, string lKilnKey, string lKilnModifier, Action lKilnStamp)
    {
        if (lKilnContext is not QKilnEntrance lKilnTarget) { return; }
        if (lKilnModifier == "Control")
        {
            if (lKilnKey == "A")
            {
                (lKilnTarget.QKilnAnchor, lKilnTarget.QKilnCaret) = (0, lKilnTarget.QKilnPattern.Length);
                lKilnTarget.QKilnPartUpdate();
                lKilnStamp();
            }

            return;
        }

        if (lKilnModifier is not ("None" or "Shift")) { return; }
        if (lKilnKey == "Space") { QKilnInputHandle(lKilnContext, " ", lKilnStamp); return; }

        string lKilnPattern = lKilnTarget.QKilnPattern;
        List<QKilnPart> lKilnParts = QKilnSpan.QKilnSpanParse(lKilnPattern, lKilnTarget.QKilnWord);
        int lKilnCaret = QKilnSpan.QKilnCaretResolve(lKilnParts, lKilnTarget.QKilnCaret, lKilnPattern.Length);
        int lKilnAnchor = QKilnSpan.QKilnCaretResolve(lKilnParts, lKilnTarget.QKilnAnchor, lKilnPattern.Length);
        bool lKilnRange = lKilnCaret != lKilnAnchor;
        int lKilnHead = Math.Min(lKilnCaret, lKilnAnchor);
        int lKilnTail = Math.Max(lKilnCaret, lKilnAnchor);

        if (lKilnKey is "Back" or "Delete")
        {
            if (lKilnRange)
            {
                (lKilnTarget.QKilnCaret, lKilnTarget.QKilnAnchor) = (lKilnHead, lKilnHead);
                QKilnPatternWrite(lKilnTarget, lKilnPattern.Remove(lKilnHead, lKilnTail - lKilnHead));
                lKilnStamp();
                return;
            }

            int lKilnEnd = QKilnCaretMove(lKilnParts, lKilnCaret, lKilnKey == "Delete", lKilnPattern.Length);
            int lKilnOffset = Math.Min(lKilnCaret, lKilnEnd);
            (lKilnTarget.QKilnCaret, lKilnTarget.QKilnAnchor) = (lKilnOffset, lKilnOffset);
            if (lKilnEnd != lKilnCaret)
            { QKilnPatternWrite(lKilnTarget, lKilnPattern.Remove(lKilnOffset, Math.Abs(lKilnEnd - lKilnCaret))); }
            else { lKilnTarget.QKilnPartUpdate(); }
            lKilnStamp();
            return;
        }

        if (lKilnKey is not ("Home" or "End" or "Left" or "Right")) { return; }

        bool lKilnShift = lKilnModifier == "Shift";
        int lKilnPosition = lKilnKey switch
        {
            "Home" => 0,
            "End" => lKilnPattern.Length,
            "Left" => !lKilnShift && lKilnRange
                ? lKilnHead
                : QKilnCaretMove(lKilnParts, lKilnCaret, false, lKilnPattern.Length),
            _ => !lKilnShift && lKilnRange
                ? lKilnTail
                : QKilnCaretMove(lKilnParts, lKilnCaret, true, lKilnPattern.Length),
        };
        lKilnTarget.QKilnCaret = lKilnPosition;
        if (!lKilnShift) { lKilnTarget.QKilnAnchor = lKilnPosition; }
        lKilnTarget.QKilnPartUpdate();
        lKilnStamp();
    }

    internal static void QKilnInputHandle(object? lKilnContext, string lKilnInput, Action lKilnStamp)
    {
        if (lKilnContext is not QKilnEntrance lKilnTarget
            || string.IsNullOrEmpty(lKilnInput)
            || lKilnInput.Any(char.IsControl))
        { return; }

        QKilnSpanInsert(lKilnTarget, lKilnInput);
        lKilnStamp();
    }

    private static void QKilnSpanInsert(QKilnEntrance qKilnEntrance, string lKilnBody)
    {
        string lKilnPattern = qKilnEntrance.QKilnPattern;
        List<QKilnPart> lKilnParts = QKilnSpan.QKilnSpanParse(lKilnPattern, qKilnEntrance.QKilnWord);
        int lKilnCaret = QKilnSpan.QKilnCaretResolve(lKilnParts, qKilnEntrance.QKilnCaret, lKilnPattern.Length);
        int lKilnAnchor = QKilnSpan.QKilnCaretResolve(lKilnParts, qKilnEntrance.QKilnAnchor, lKilnPattern.Length);
        int lKilnHead = Math.Min(lKilnCaret, lKilnAnchor);
        int lKilnTail = Math.Max(lKilnCaret, lKilnAnchor);
        string lKilnBase = lKilnTail > lKilnHead ? lKilnPattern.Remove(lKilnHead, lKilnTail - lKilnHead) : lKilnPattern;
        int lKilnEnd = lKilnHead + lKilnBody.Length;
        (qKilnEntrance.QKilnCaret, qKilnEntrance.QKilnAnchor) = (lKilnEnd, lKilnEnd);
        QKilnPatternWrite(qKilnEntrance, lKilnBase.Insert(lKilnHead, lKilnBody));
    }

    private static void QKilnPatternWrite(QKilnEntrance qKilnEntrance, string lKilnValue)
    {
        qKilnEntrance.QKilnPatternEdit = true;
        qKilnEntrance.QKilnFieldSync(0, lKilnValue, nameof(QKilnEntrance.QKilnPattern));
        qKilnEntrance.QKilnPartUpdate();
    }

    private static int QKilnCaretMove(
        List<QKilnPart> lKilnParts, int lKilnOffset, bool lKilnDirection, int lKilnLimit)
    {
        if (!lKilnDirection)
        {
            if (lKilnOffset <= 0) { return 0; }
            QKilnPart? lKilnItem = lKilnParts.FirstOrDefault(
                lKilnPart => lKilnPart.QKilnPartKind != QKilnPartKind.QKilnPartSpan
                    && lKilnPart.QKilnPartEnd == lKilnOffset);
            return lKilnItem is not null ? lKilnItem.QKilnPartHead : lKilnOffset - 1;
        }

        if (lKilnOffset >= lKilnLimit) { return lKilnLimit; }
        QKilnPart? lKilnRight = lKilnParts.FirstOrDefault(
            lKilnPart => lKilnPart.QKilnPartKind != QKilnPartKind.QKilnPartSpan
                && lKilnPart.QKilnPartHead == lKilnOffset);
        return lKilnRight is not null ? lKilnRight.QKilnPartEnd : lKilnOffset + 1;
    }
}

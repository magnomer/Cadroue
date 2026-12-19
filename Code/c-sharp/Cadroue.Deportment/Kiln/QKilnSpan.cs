using System.Globalization;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnSpan
{
    internal static readonly string[] QKilnTokens =
    [
        "Prefix",
        "OriginalName",
        "SectionNumber",
        "SectionName",
        "SectionStart",
        "SectionEnd",
        "SectionDuration",
        "Date",
        "Time",
        "Suffix",
    ];

    internal static int QKilnCaretResolve(List<QKilnPart> lKilnParts, int lKilnCaret, int lKilnLimit)
    {
        int lKilnOffset = Math.Clamp(lKilnCaret, 0, lKilnLimit);
        foreach (QKilnPart lKilnPart in lKilnParts)
        {
            if (lKilnPart.QKilnPartKind != QKilnPartKind.QKilnPartSpan
                && lKilnOffset > lKilnPart.QKilnPartHead
                && lKilnOffset < lKilnPart.QKilnPartEnd)
            {
                return lKilnPart.QKilnPartEnd;
            }
        }

        return lKilnOffset;
    }

    internal static QKilnPart[] QKilnPartBuild(
        List<QKilnPart> lKilnSource, string lKilnPattern, int lKilnCaret, int lKilnAnchor)
    {
        int lKilnHead = Math.Min(lKilnCaret, lKilnAnchor);
        int lKilnTail = Math.Max(lKilnCaret, lKilnAnchor);
        QKilnPart lKilnMarker = new(
            QKilnPartKind.QKilnPartCaret, QKilnPartHead: lKilnCaret, QKilnPartEnd: lKilnCaret);
        List<QKilnPart> lKilnParts = [];
        bool lKilnState = false;

        void QKilnCaretAdd(int lKilnPosition)
        {
            if (lKilnState || lKilnCaret != lKilnPosition) { return; }
            lKilnParts.Add(lKilnMarker);
            lKilnState = true;
        }

        QKilnCaretAdd(0);
        foreach (QKilnPart lKilnPart in lKilnSource)
        {
            if (lKilnPart.QKilnPartKind == QKilnPartKind.QKilnPartSpan)
            {
                for (int lKilnIndex = lKilnPart.QKilnPartHead; lKilnIndex < lKilnPart.QKilnPartEnd; lKilnIndex++)
                {
                    QKilnCaretAdd(lKilnIndex);
                    bool lKilnRange = lKilnTail > lKilnHead && lKilnIndex >= lKilnHead && lKilnIndex < lKilnTail;
                    lKilnParts.Add(new QKilnPart(
                        QKilnPartKind.QKilnPartSpan,
                        lKilnPattern.Substring(lKilnIndex, 1),
                        QKilnPartRange: lKilnRange,
                        QKilnPartHead: lKilnIndex,
                        QKilnPartEnd: lKilnIndex + 1));
                    QKilnCaretAdd(lKilnIndex + 1);
                }

                continue;
            }

            QKilnCaretAdd(lKilnPart.QKilnPartHead);
            bool lKilnChipRange = lKilnTail > lKilnHead
                && lKilnPart.QKilnPartHead >= lKilnHead
                && lKilnPart.QKilnPartEnd <= lKilnTail;
            lKilnParts.Add(lKilnPart with { QKilnPartRange = lKilnChipRange });
            QKilnCaretAdd(lKilnPart.QKilnPartEnd);
        }

        if (!lKilnState) { lKilnParts.Add(lKilnMarker); }
        return lKilnParts.ToArray();
    }

    internal static List<QKilnPart> QKilnSpanParse(string lKilnPattern, Func<string, string> lKilnWord)
    {
        List<QKilnPart> lKilnParts = [];
        int lKilnIndex = 0;
        while (lKilnIndex < lKilnPattern.Length)
        {
            int lKilnHead = lKilnPattern.IndexOf('{', lKilnIndex);
            if (lKilnHead < 0)
            {
                lKilnParts.Add(new QKilnPart(
                    QKilnPartKind.QKilnPartSpan, lKilnPattern.Substring(lKilnIndex),
                    QKilnPartHead: lKilnIndex, QKilnPartEnd: lKilnPattern.Length));
                break;
            }

            if (lKilnHead > lKilnIndex)
            {
                lKilnParts.Add(new QKilnPart(
                    QKilnPartKind.QKilnPartSpan, lKilnPattern.Substring(lKilnIndex, lKilnHead - lKilnIndex),
                    QKilnPartHead: lKilnIndex, QKilnPartEnd: lKilnHead));
            }

            int lKilnEnd = lKilnPattern.IndexOf('}', lKilnHead + 1);
            if (lKilnEnd < 0)
            {
                lKilnParts.Add(new QKilnPart(
                    QKilnPartKind.QKilnPartSpan, lKilnPattern.Substring(lKilnHead),
                    QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnPattern.Length));
                break;
            }

            string lKilnBody = lKilnPattern.Substring(lKilnHead, lKilnEnd - lKilnHead + 1);
            string lKilnToken = lKilnPattern.Substring(lKilnHead + 1, lKilnEnd - lKilnHead - 1);
            lKilnParts.Add(QKilnPartResolve(lKilnBody, lKilnToken, lKilnHead, lKilnEnd + 1, lKilnWord));
            lKilnIndex = lKilnEnd + 1;
        }

        return lKilnParts;
    }

    private static QKilnPart QKilnPartResolve(
        string lKilnBody, string lKilnToken, int lKilnHead, int lKilnEnd, Func<string, string> lKilnWord)
    {
        int lKilnIndex = lKilnToken.IndexOf(':');
        string lKilnTokenName = (lKilnIndex >= 0 ? lKilnToken.Substring(0, lKilnIndex) : lKilnToken).Trim();
        uint lKilnCount = 1;
        if (lKilnIndex >= 0
            && (!uint.TryParse(lKilnToken.Substring(lKilnIndex + 1).Trim(), out lKilnCount) || lKilnCount == 0))
        {
            return new QKilnPart(
                QKilnPartKind.QKilnPartSpan, lKilnBody, QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnEnd);
        }

        if (string.Equals(lKilnTokenName, "Backspace", StringComparison.OrdinalIgnoreCase))
        {
            return new QKilnPart(
                QKilnPartKind.QKilnPartBackspace, lKilnBody,
                QKilnPartCount: lKilnCount.ToString(CultureInfo.InvariantCulture),
                QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnEnd);
        }

        if (string.Equals(lKilnTokenName, "Delete", StringComparison.OrdinalIgnoreCase))
        {
            return new QKilnPart(
                QKilnPartKind.QKilnPartEraser, lKilnBody,
                QKilnPartCount: lKilnCount.ToString(CultureInfo.InvariantCulture),
                QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnEnd);
        }

        if (lKilnIndex < 0
            && QKilnTokens.FirstOrDefault(
                lKilnItem => string.Equals(lKilnItem, lKilnTokenName, StringComparison.OrdinalIgnoreCase))
                is { } lKilnEntry)
        {
            return new QKilnPart(
                QKilnPartKind.QKilnPartChip, lKilnBody,
                lKilnWord("Encoder.Field.Output." + lKilnEntry),
                QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnEnd);
        }

        return new QKilnPart(
            QKilnPartKind.QKilnPartSpan, lKilnBody, QKilnPartHead: lKilnHead, QKilnPartEnd: lKilnEnd);
    }
}

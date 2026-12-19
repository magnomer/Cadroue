using System.Globalization;
using System.Text;
using Cadroue.Capsule;
using Cadroue.Reception;

namespace Cadroue.Deportment;

public sealed class QSeismographEntrance
{
    private static readonly QSeismographTrace QSeismographAbsence = new([]);

    private readonly LSeismographEntrance _lSeismographEntrance;
    private readonly LSkylineEntrance _lSeismographSkyline;
    private readonly HashSet<Guid> _qSeismographTabGroup = [];
    private bool _qSeismographAttachment;
    private bool _qSeismographDefault = true;

    private QSeismographEntrance(LSeismographEntrance lSeismograph, LSkylineEntrance lSkyline)
    {
        _lSeismographEntrance = lSeismograph;
        _lSeismographSkyline = lSkyline;
    }

    public static QSeismographEntrance QSeismographEntranceCreate(
        LSeismographEntrance lSeismograph,
        LSkylineEntrance lSkyline) =>
        new(lSeismograph, lSkyline);

    public void QSeismographEntranceOpen()
    {
        if (_qSeismographAttachment)
            return;

        _qSeismographAttachment = true;
    }

    public void QSeismographEntranceClose()
    {
        if (!_qSeismographAttachment)
            return;

        _qSeismographAttachment = false;
        _qSeismographTabGroup.Clear();
    }

    public event Action? QSeismographAlteration;

    public void QSeismographOptionApply(bool lSeismographDefault) => _qSeismographDefault = lSeismographDefault;

    public void QSeismographEntranceSelect(Guid lSeismographTab, bool lSeismographNoticeFlag = true)
    {
        if (lSeismographTab == Guid.Empty || _qSeismographTabGroup.Contains(lSeismographTab)) { return; }
        LSeismographToggleState lSeismographState = _lSeismographEntrance.LSeismographToggleRead(lSeismographTab);
        if (lSeismographState == LSeismographToggleState.LSeismographToggleAbsence) { return; }
        _ = _qSeismographTabGroup.Add(lSeismographTab);
        bool lSeismographStatus = lSeismographState == LSeismographToggleState.LSeismographToggleActivity;
        if (lSeismographStatus != _qSeismographDefault
            && _lSeismographEntrance.LSeismographToggleSet(lSeismographTab, _qSeismographDefault)
                == LSeismographVerdict.LSeismographAcceptance && lSeismographNoticeFlag)
        { QSeismographAlteration?.Invoke(); }
    }

    public LSeismographToggleState QSeismographStateRead(Guid lSeismographTab) =>
        _lSeismographEntrance.LSeismographToggleRead(lSeismographTab);

    public LSeismographVerdict QSeismographEntranceToggle(Guid lSeismographTab)
    {
        LSeismographToggleState lSeismographState = QSeismographStateRead(lSeismographTab);
        LSeismographVerdict lSeismographVerdict = lSeismographState == LSeismographToggleState.LSeismographToggleAbsence
            ? LSeismographVerdict.LSeismographReasonAbsence
            : _lSeismographEntrance.LSeismographToggleSet(lSeismographTab,
                lSeismographState == LSeismographToggleState.LSeismographToggleRest);
        if (lSeismographVerdict == LSeismographVerdict.LSeismographAcceptance)
        { QSeismographAlteration?.Invoke(); }
        return lSeismographVerdict;
    }
    public QSeismographTrace QSeismographEntranceRead(
        Guid lSeismographTab,
        TimeSpan lSeismographOrigin,
        TimeSpan lSeismographEnd,
        double lSeismographWidth,
        double lSeismographTop,
        double lSeismographHeight)
    {
        if (!_qSeismographAttachment || !double.IsFinite(lSeismographWidth)
            || lSeismographWidth <= 0d || lSeismographWidth > int.MaxValue)
            return QSeismographAbsence;

        int lSeismographColumns = (int)Math.Ceiling(lSeismographWidth);
        var lSeismographReading = _lSeismographEntrance.LSeismographEntranceRead(
            lSeismographTab, LSeismographLane.LSeismographSourceLane,
            lSeismographOrigin, lSeismographEnd, uint.CreateChecked(lSeismographColumns));
        if (lSeismographReading.LSeismographVerdict != LSeismographVerdict.LSeismographAcceptance
            || lSeismographReading.LSeismographStatus != LSeismographStatus.LSeismographReadyStatus
            || lSeismographReading.LSeismographLevelList.Length == 0)
            return QSeismographAbsence;
        IReadOnlyList<LSkylinePoint> lSeismographPoints =
            lSeismographColumns > 1 && double.IsFinite(lSeismographHeight) && lSeismographHeight > 2d
                ? _lSeismographSkyline.LSkylineEntranceResolve(new LSkylineQuery(
                    0d,
                    lSeismographTop + (lSeismographHeight / 2d),
                    (lSeismographHeight / 2d) - 1d,
                    lSeismographReading.LSeismographLevelList))
                : [];
        return new QSeismographTrace(lSeismographPoints);
    }

    public static string QSeismographWaveFormat(IReadOnlyList<LSkylinePoint> lSeismographPointList)
    {
        if (lSeismographPointList.Count == 0) { return string.Empty; }
        StringBuilder lSeismographBuilder = new(lSeismographPointList.Count * 12);
        foreach (LSkylinePoint lSeismographPoint in lSeismographPointList)
        {
            if (lSeismographBuilder.Length > 0) { _ = lSeismographBuilder.Append(' '); }
            _ = lSeismographBuilder.AppendFormat(
                CultureInfo.InvariantCulture,
                "{0:0.##},{1:0.##}",
                lSeismographPoint.LSkylinePointAbscissa,
                lSeismographPoint.LSkylinePointOrdinate);
        }
        return lSeismographBuilder.ToString();
    }
}

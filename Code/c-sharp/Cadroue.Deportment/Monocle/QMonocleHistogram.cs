using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleHistogram
{
    private LRegimenHistogramReply? _qMonocleData;
    private string _qMonocleSource = string.Empty;
    private double _qMonocleCursor = double.NaN;

    internal void QMonocleHistogramClear()
    {
        _qMonocleData = null;
        _qMonocleSource = string.Empty;
        _qMonocleCursor = double.NaN;
    }

    internal bool QMonocleHistogramMatch(string lMonocleSource, double lMonocleCursor) =>
        _qMonocleData is { LRegimenStatus: LRegimenHistogramStatus.LRegimenHistogramValue }
        && _qMonocleSource == lMonocleSource
        && Math.Abs(_qMonocleCursor - lMonocleCursor) < 0.05;

    internal void QMonocleHistogramSet(
        string lMonocleSource, double lMonocleCursor, LRegimenHistogramReply lMonocleData)
    {
        _qMonocleSource = lMonocleSource;
        _qMonocleCursor = lMonocleCursor;
        _qMonocleData = lMonocleData;
    }

    internal (double, double)[] QMonocleHistogramBuild(byte? lMonocleChannel)
    {
        if (_qMonocleData is not { LRegimenStatus: LRegimenHistogramStatus.LRegimenHistogramValue } lMonocleHistogram)
            return [];
        uint[] lMonocleBinList = lMonocleChannel switch
        {
            1 => lMonocleHistogram.LRegimenHistogramRed,
            2 => lMonocleHistogram.LRegimenHistogramGreen,
            3 => lMonocleHistogram.LRegimenHistogramBlue,
            _ => lMonocleHistogram.LRegimenHistogramMaster,
        };
        return QMonocleEntrance.QMonocleHistogramBuild(lMonocleBinList);
    }
}

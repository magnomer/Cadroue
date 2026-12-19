using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QDeckingEntrance : ObservableObject
{
    private readonly Func<string, string> _qDeckingPhrase;
    private readonly QRosterEntrance _qDeckingRoster;
    private readonly QStarterEntrance _qDeckingStarter;
    private readonly QAlmanacEntrance _qDeckingAlmanac;
    private readonly QProcessingEntrance _qDeckingProcessing;
    private readonly QPresetEntrance _qDeckingPreset;
    private readonly QCoveyEntrance _qDeckingCovey;
    private readonly QWatchmanEntrance _qDeckingWatchman;
    private readonly QMonocleEntrance _qDeckingMonocle;
    private readonly QVernierEntrance _qDeckingVernier;
    private readonly QCompassEntrance _qDeckingCompass;
    private readonly QVitrineEntrance _qDeckingVitrine;
    private readonly QLadingEntrance _qDeckingLading;
    private readonly QLadderEntrance _qDeckingLadder;
    private readonly QWellspringEntrance _qDeckingWellspring;
    private readonly QClinicEntrance _qDeckingClinic;
    private readonly QFlowEntrance _qDeckingFlow;
    private readonly QWeirEntrance _qDeckingWeir;
    private readonly QDeckingLayout _qDeckingLayout = new();
    private Func<double>? _qDeckingHostReader;
    private bool _qDeckingOpenFlag;
    private int _qDeckingRevision;

    [ObservableProperty] private bool _qDeckingSurfaceState = true;
    [ObservableProperty] private bool _qDeckingSourceState = true;
    [ObservableProperty] private bool _qDeckingBatchState;
    [ObservableProperty] private bool _qDeckingNoticeState;
    [ObservableProperty] private bool _qDeckingExportState = true;
    [ObservableProperty] private bool _qDeckingSurfaceAccess = true;
    [ObservableProperty] private bool _qDeckingBatchAccess = true;
    [ObservableProperty] private string _qDeckingNoticeWording = string.Empty;
    [ObservableProperty] private double _qDeckingSurfaceWidth = double.NaN;
    [ObservableProperty] private bool _qDeckingSectionState = true;
    [ObservableProperty] private bool _qDeckingGroupState;
    [ObservableProperty] private bool _qDeckingStageState = true;
    [ObservableProperty] private bool _qDeckingFixState;
    [ObservableProperty] private bool _qDeckingInspectorState;
    [ObservableProperty] private bool _qDeckingDetectorState = true;
    [ObservableProperty] private bool _qDeckingChannelState;
    [ObservableProperty] private bool _qDeckingFileGutter = true;
    [ObservableProperty] private bool _qDeckingSectionGutter = true;
    [ObservableProperty] private bool _qDeckingStageGutter = true;
    [ObservableProperty] private bool _qDeckingMiddleGutter = true;
    [ObservableProperty] private bool _qDeckingViewerGutter = true;

    private QDeckingEntrance(
        Func<string, string> qDeckingPhrase,
        QRosterEntrance qDeckingRoster, QStarterEntrance qDeckingStarter, QAlmanacEntrance qDeckingAlmanac,
        QProcessingEntrance qDeckingProcessing, QPresetEntrance qDeckingPreset, QCoveyEntrance qDeckingCovey,
        QWatchmanEntrance qDeckingWatchman, QMonocleEntrance qDeckingMonocle, QVernierEntrance qDeckingVernier,
        QCompassEntrance qDeckingCompass, QVitrineEntrance qDeckingVitrine,
        QLadingEntrance qDeckingLading, QLadderEntrance qDeckingLadder, QWellspringEntrance qDeckingWellspring,
        QClinicEntrance qDeckingClinic, QFlowEntrance qDeckingFlow, QWeirEntrance qDeckingWeir) =>
        (_qDeckingPhrase, _qDeckingRoster, _qDeckingStarter,
            _qDeckingAlmanac, _qDeckingProcessing, _qDeckingPreset, _qDeckingCovey, _qDeckingWatchman,
            _qDeckingMonocle, _qDeckingVernier, _qDeckingCompass, _qDeckingVitrine, _qDeckingLading,
            _qDeckingLadder, _qDeckingWellspring, _qDeckingClinic, _qDeckingFlow, _qDeckingWeir) =
        (qDeckingPhrase, qDeckingRoster, qDeckingStarter,
            qDeckingAlmanac, qDeckingProcessing, qDeckingPreset, qDeckingCovey, qDeckingWatchman,
            qDeckingMonocle, qDeckingVernier, qDeckingCompass, qDeckingVitrine, qDeckingLading,
            qDeckingLadder, qDeckingWellspring, qDeckingClinic, qDeckingFlow, qDeckingWeir);

    public QRosterEntrance QDeckingRoster => _qDeckingRoster;
    public QStarterEntrance QDeckingStarter => _qDeckingStarter;
    public QAlmanacEntrance QDeckingAlmanac => _qDeckingAlmanac;
    public QProcessingEntrance QDeckingProcessing => _qDeckingProcessing;
    public QPresetEntrance QDeckingPreset => _qDeckingPreset;
    public QCoveyEntrance QDeckingCovey => _qDeckingCovey;
    public QWatchmanEntrance QDeckingWatchman => _qDeckingWatchman;
    public QMonocleEntrance QDeckingMonocle => _qDeckingMonocle;
    public QVernierEntrance QDeckingVernier => _qDeckingVernier;
    public QCompassEntrance QDeckingCompass => _qDeckingCompass;
    public QVitrineEntrance QDeckingVitrine => _qDeckingVitrine;
    public QLadingEntrance QDeckingLading => _qDeckingLading;
    public QLadderEntrance QDeckingLadder => _qDeckingLadder;
    public QWellspringEntrance QDeckingWellspring => _qDeckingWellspring;
    public QClinicEntrance QDeckingClinic => _qDeckingClinic;
    public QFlowEntrance QDeckingFlow => _qDeckingFlow;
    public QWeirEntrance QDeckingWeir => _qDeckingWeir;
    public IReadOnlyList<QDeckingColumn> QDeckingColumnList => _qDeckingLayout.QDeckingColumnList;

    public static QDeckingEntrance QDeckingEntranceCreate(
        Func<string, string> qDeckingPhrase,
        QRosterEntrance qDeckingRoster, QStarterEntrance qDeckingStarter, QAlmanacEntrance qDeckingAlmanac,
        QProcessingEntrance qDeckingProcessing, QPresetEntrance qDeckingPreset, QCoveyEntrance qDeckingCovey,
        QWatchmanEntrance qDeckingWatchman, QMonocleEntrance qDeckingMonocle, QVernierEntrance qDeckingVernier,
        QCompassEntrance qDeckingCompass, QVitrineEntrance qDeckingVitrine,
        QLadingEntrance qDeckingLading, QLadderEntrance qDeckingLadder, QWellspringEntrance qDeckingWellspring,
        QClinicEntrance qDeckingClinic, QFlowEntrance qDeckingFlow, QWeirEntrance qDeckingWeir) =>
        new(qDeckingPhrase, qDeckingRoster, qDeckingStarter,
            qDeckingAlmanac, qDeckingProcessing, qDeckingPreset, qDeckingCovey, qDeckingWatchman,
            qDeckingMonocle, qDeckingVernier, qDeckingCompass, qDeckingVitrine, qDeckingLading,
            qDeckingLadder, qDeckingWellspring, qDeckingClinic, qDeckingFlow, qDeckingWeir);

    internal event Action? QDeckingLayoutAlteration;
    internal LDioramaLayout[] QDeckingLayoutRead() => _qDeckingLayout.QDeckingLayoutRead();
    internal void QDeckingLayoutApply(LDioramaLayout[] qDeckingList) =>
        _qDeckingLayout.QDeckingLayoutApply(qDeckingList);

    public void QDeckingInspectorSet(bool qDeckingCollapse) =>
        QDeckingPaneSet(QDeckingInspectorState, 6, qDeckingCollapse);
    public void QDeckingFixSet(bool qDeckingCollapse) =>
        QDeckingPaneSet(QDeckingFixState, 6, qDeckingCollapse);
    public void QDeckingDetectorSet(bool qDeckingCollapse) =>
        QDeckingPaneSet(QDeckingDetectorState, 6, qDeckingCollapse);
    public void QDeckingFileSet(bool qDeckingCollapse) => QDeckingPaneSet(true, 0, qDeckingCollapse);
    private void QDeckingSectionSet(bool qDeckingCollapse) =>
        QDeckingPaneSet(QDeckingSectionState, 2, qDeckingCollapse);
    private void QDeckingGroupSet(bool qDeckingCollapse) =>
        QDeckingPaneSet(QDeckingGroupState, 2, qDeckingCollapse);
    public void QDeckingStageSet(bool qDeckingCollapse) => QDeckingPaneSet(QDeckingStageState, 4, qDeckingCollapse);
    private void QDeckingExportSet(bool qDeckingCollapse) => QDeckingPaneSet(true, 10, qDeckingCollapse);

    private void QDeckingPaneSet(bool qDeckingState, int qDeckingIndex, bool qDeckingCollapse)
    {
        if (!qDeckingState || !_qDeckingLayout.QDeckingPaneSet(qDeckingIndex, qDeckingCollapse)) return;
        QDeckingLayoutPublish();
        QDeckingLayoutAlteration?.Invoke();
    }

    private void QDeckingBatchSet(double[] qDeckingWidthList)
    {
        if (_qDeckingLayout.QDeckingBatchSet(qDeckingWidthList)) QDeckingLayoutAlteration?.Invoke();
    }

    public void QDeckingDropCheck(Action qDeckingRejectAction)
    {
        if (!QDeckingSurfaceState || !QDeckingSurfaceAccess) { qDeckingRejectAction(); }
    }

    public static void QDeckingHostAttach(
        object? qDeckingContext, Func<double> qDeckingHostReader, Func<double> qDeckingHeightReader,
        Func<double> qDeckingMinimumReader)
    {
        if (qDeckingContext is not QDeckingEntrance qDeckingTarget) { return; }
        qDeckingTarget._qDeckingHostReader = qDeckingHostReader;
        qDeckingTarget.QDeckingFlow.QFlowHostAttach(qDeckingHeightReader, qDeckingMinimumReader);
        qDeckingTarget.QDeckingScrollSync();
    }

    public static void QDeckingHostDetach(object? qDeckingContext)
    {
        if (qDeckingContext is QDeckingEntrance qDeckingTarget) { qDeckingTarget.QDeckingHostDetach(); }
    }

    public static void QDeckingGridAttach(object? qDeckingContext, Func<double[]> qDeckingWidthReader)
    {
        if (qDeckingContext is not QDeckingEntrance qDeckingTarget) { return; }
        qDeckingTarget._qDeckingLayout.QDeckingGridAttach(qDeckingWidthReader);
        qDeckingTarget.QDeckingLayoutPublish();
    }

    public static void QDeckingGridDetach(object? qDeckingContext)
    {
        if (qDeckingContext is QDeckingEntrance qDeckingTarget) { qDeckingTarget.QDeckingGridDetach(); }
    }

    public static void QDeckingColumnMove(object? qDeckingContext, int qDeckingGutter, double qDeckingDelta)
    {
        if (qDeckingContext is QDeckingEntrance qDeckingTarget
            && qDeckingTarget._qDeckingLayout.QDeckingColumnMove(qDeckingGutter, qDeckingDelta))
        { qDeckingTarget.QDeckingScrollSync(); qDeckingTarget.QDeckingLayoutAlteration?.Invoke(); }
    }

    public static void QDeckingScrollSync(object? qDeckingContext)
    {
        if (qDeckingContext is QDeckingEntrance qDeckingTarget) { qDeckingTarget.QDeckingScrollSync(); }
    }

    public void QDeckingHostDetach()
    {
        _qDeckingHostReader = null;
        QDeckingFlow.QFlowHostDetach();
        QDeckingSurfaceWidth = double.NaN;
    }

    public void QDeckingGridDetach() => _qDeckingLayout.QDeckingGridDetach();

    public void QDeckingScrollSync()
    {
        if (_qDeckingHostReader?.Invoke() is { } qDeckingHostWidth
            && _qDeckingLayout.QDeckingScrollRead(qDeckingHostWidth) is { } qDeckingWidth
            && QDeckingSurfaceWidth != qDeckingWidth)
        { QDeckingSurfaceWidth = qDeckingWidth; }
    }

    public void QDeckingEntranceOpen(Action<Action> qDeckingDispatchAction)
    {
        if (_qDeckingOpenFlag) { return; }
        _qDeckingOpenFlag = true;
        _qDeckingStarter.QStarterEntranceOpen();
        _qDeckingAlmanac.QAlmanacEntranceOpen(qDeckingDispatchAction);
        _qDeckingProcessing.QProcessingEntranceOpen();
        _qDeckingPreset.QPresetEntranceOpen();
        _qDeckingWatchman.QWatchmanEntranceOpen();
        _qDeckingMonocle.QMonocleEntranceOpen();
        _qDeckingVernier.QVernierEntranceOpen();
        _qDeckingCompass.QCompassEntranceOpen(qDeckingDispatchAction);
        _qDeckingVitrine.QVitrineEntranceOpen(qDeckingDispatchAction);
        _qDeckingLading.QLadingEntranceOpen();
        _qDeckingLadder.QLadderEntranceOpen();
        _qDeckingCovey.QCoveyEntranceOpen();
        _qDeckingWellspring.QWellspringEntranceOpen();
        _qDeckingClinic.QClinicEntranceOpen();
        _qDeckingFlow.QFlowEntranceOpen();
        _qDeckingWeir.QWeirEntranceOpen();
        _qDeckingRoster.QRosterEntranceOpen();
        _qDeckingLadder.QLadderCollapseAlteration += QDeckingSectionSet;
        _qDeckingCovey.QCoveyCollapseAlteration += QDeckingGroupSet;
        _qDeckingPreset.QPresetCollapseAlteration += QDeckingExportSet;
        _qDeckingRoster.QRosterPaneAlteration += QDeckingBatchSet;
    }

    private void QDeckingEntranceShow(LQuireKind qDeckingKind)
    {
        if (!_qDeckingOpenFlag) { return; }
        QDeckingNoticeState = false;
        bool qDeckingBatchFlag = qDeckingKind is LQuireKind.LQuireKindBatch;
        QDeckingLayoutPublish();
        QDeckingSurfaceState = !qDeckingBatchFlag;
        QDeckingSourceState = qDeckingKind is not (LQuireKind.LQuireKindMerger or LQuireKind.LQuireKindBatch);
        _qDeckingVitrine.QVitrineSurfaceSet(QDeckingSurfaceState);
        QDeckingBatchState = qDeckingBatchFlag;
        QDeckingExportState = qDeckingKind is not LQuireKind.LQuireKindChannel;
    }

    private void QDeckingEntranceRelease(string qDeckingWording)
    {
        if (!_qDeckingOpenFlag) { return; }
        QDeckingSurfaceState = false;
        _qDeckingVitrine.QVitrineSurfaceSet(false);
        QDeckingBatchState = false;
        QDeckingNoticeWording = qDeckingWording;
        QDeckingNoticeState = true;
    }

    public void QDeckingStateSet(LQuireKind qDeckingKind, bool qDeckingState)
    {
        if (qDeckingKind is LQuireKind.LQuireKindBatch)
        {
            QDeckingBatchAccess = qDeckingState;
            return;
        }

        QDeckingSurfaceAccess = qDeckingState;
    }

    public void QDeckingEntranceClose()
    {
        if (!_qDeckingOpenFlag) { return; }
        _qDeckingOpenFlag = false;
        _qDeckingLadder.QLadderCollapseAlteration -= QDeckingSectionSet;
        _qDeckingCovey.QCoveyCollapseAlteration -= QDeckingGroupSet;
        _qDeckingPreset.QPresetCollapseAlteration -= QDeckingExportSet;
        _qDeckingRoster.QRosterPaneAlteration -= QDeckingBatchSet;
        _qDeckingRevision++;
        _qDeckingCovey.QCoveyEntranceClose();
        _qDeckingLadder.QLadderEntranceClose();
        _qDeckingStarter.QStarterEntranceClose();
        _qDeckingAlmanac.QAlmanacEntranceClose();
        _qDeckingProcessing.QProcessingEntranceClose();
        _qDeckingPreset.QPresetEntranceClose();
        _qDeckingWatchman.QWatchmanEntranceClose();
        _qDeckingMonocle.QMonocleEntranceClose();
        _qDeckingVernier.QVernierEntranceClose();
        _qDeckingCompass.QCompassEntranceClose();
        _qDeckingVitrine.QVitrineEntranceClose();
        _qDeckingLading.QLadingEntranceClose();
        _qDeckingWellspring.QWellspringEntranceClose();
        _qDeckingClinic.QClinicEntranceClose();
        _qDeckingFlow.QFlowEntranceClose();
        _qDeckingWeir.QWeirEntranceClose();
        _qDeckingRoster.QRosterEntranceClose();
        _qDeckingLayout.QDeckingLayoutApply([]);
        QDeckingLayoutPublish();
        QDeckingGridDetach();
        QDeckingHostDetach();
    }

    private void QDeckingSuspend(string qDeckingWording)
    {
        _qDeckingRoster.QRosterEntranceSuspend();
        _qDeckingStarter.QStarterEntranceSuspend();
        QDeckingEntranceRelease(qDeckingWording);
        _qDeckingCovey.QCoveyEntranceShow(Guid.Empty);
        _qDeckingWeir.QWeirEntranceShow(Guid.Empty);
    }

    private void QDeckingLayoutPublish()
    {
        QDeckingSectionState = _qDeckingLayout.QDeckingSectionState;
        QDeckingGroupState = _qDeckingLayout.QDeckingGroupState;
        QDeckingStageState = _qDeckingLayout.QDeckingStageState;
        QDeckingFixState = _qDeckingLayout.QDeckingFixState;
        QDeckingInspectorState = _qDeckingLayout.QDeckingInspectorState;
        QDeckingDetectorState = _qDeckingLayout.QDeckingDetectorState;
        QDeckingChannelState = _qDeckingLayout.QDeckingChannelState;
        QDeckingFileGutter = _qDeckingLayout.QDeckingFileGutter;
        QDeckingSectionGutter = _qDeckingLayout.QDeckingSectionGutter;
        QDeckingStageGutter = _qDeckingLayout.QDeckingStageGutter;
        QDeckingMiddleGutter = _qDeckingLayout.QDeckingMiddleGutter;
        QDeckingViewerGutter = _qDeckingLayout.QDeckingViewerGutter;
        QDeckingScrollSync();
    }

    private void QDeckingLayoutRestore(LQuireKind qDeckingKind)
    {
        if (qDeckingKind == LQuireKind.LQuireKindBatch)
        {
            _qDeckingRoster.QRosterPaneApply(_qDeckingLayout.QDeckingWeightRead());
            return;
        }
        _qDeckingLading.QLadingCollapseSet(_qDeckingLayout.QDeckingCollapsedCheck(0));
        bool qDeckingSection = _qDeckingLayout.QDeckingCollapsedCheck(2);
        if (QDeckingSectionState) _qDeckingLadder.QLadderCollapseSet(qDeckingSection);
        if (QDeckingGroupState) _qDeckingCovey.QCoveyCollapseSet(qDeckingSection);
        if (QDeckingStageState) _qDeckingProcessing.QProcessingCollapseSet(_qDeckingLayout.QDeckingCollapsedCheck(4));
        bool qDeckingFold = _qDeckingLayout.QDeckingCollapsedCheck(6);
        if (QDeckingInspectorState) _qDeckingMonocle.QMonocleCollapseSet(qDeckingFold);
        if (QDeckingDetectorState) _qDeckingWatchman.QWatchmanCollapseSet(qDeckingFold);
        if (QDeckingFixState) _qDeckingClinic.QClinicCollapseSet(qDeckingFold);
        _qDeckingPreset.QPresetCollapseSet(_qDeckingLayout.QDeckingExportFold);
    }

    public event Action<LQuireTitle[]>? QDeckingAlteration;

    internal bool QDeckingSync(LQuireTitle[] qDeckingList, LQuireTitle qDeckingTab)
    {
        if (!_qDeckingOpenFlag) { return false; }
        int qDeckingRevision = ++_qDeckingRevision;
        QDeckingAlteration?.Invoke(qDeckingList);
        if (qDeckingRevision != _qDeckingRevision) { return false; }
        Guid qDeckingIdentity = qDeckingTab.LQuireIdentity;
        LQuireKind? qDeckingKind = qDeckingTab.LQuireSelection ? qDeckingTab.LQuireKind : null;
        try
        {
            _qDeckingCovey.QCoveyEntranceShow(
                qDeckingKind == LQuireKind.LQuireKindMerger ? qDeckingIdentity : Guid.Empty);
        }
        catch (Exception)
        {
            QDeckingSuspend(_qDeckingPhrase("Tab.Fault.Unknown"));
            return false;
        }

        if (qDeckingRevision != _qDeckingRevision) { return false; }
        bool qDeckingLayoutFlag = _qDeckingLayout.QDeckingLayoutSelect(qDeckingList,
            qDeckingKind is null ? Guid.Empty : qDeckingIdentity, qDeckingKind);
        if (qDeckingKind is null) { QDeckingEntranceRelease(_qDeckingPhrase("Tab.Empty")); }
        else
        {
            QDeckingEntranceShow(qDeckingKind.Value);
            if (qDeckingLayoutFlag) QDeckingLayoutRestore(qDeckingKind.Value);
        }
        _qDeckingStarter.QStarterEntranceSelect(qDeckingIdentity);
        if (qDeckingRevision != _qDeckingRevision) { return false; }
        _qDeckingWeir.QWeirEntranceShow(qDeckingKind == LQuireKind.LQuireKindChannel
            ? qDeckingIdentity : Guid.Empty);
        if (qDeckingRevision != _qDeckingRevision) { return false; }
        _qDeckingRoster.QRosterEntranceShow(qDeckingKind == LQuireKind.LQuireKindBatch
            ? qDeckingIdentity : Guid.Empty);
        return qDeckingRevision == _qDeckingRevision;
    }
}

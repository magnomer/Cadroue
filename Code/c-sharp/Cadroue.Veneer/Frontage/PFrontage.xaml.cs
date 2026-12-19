using System.ComponentModel;
using System.Windows;
using System.Windows.Input;
using Cadroue.Deportment;

namespace Cadroue.Veneer;

public sealed partial class PFrontageWindow : Window
{
    public PFrontageWindow() => InitializeComponent();

    public void PFrontageAttach(QCasementEntrance lFrontageCasement)
    {
        void PFrontageShellHandle(object lFrontageModel)
        {
            DataContext = lFrontageModel;
            lFrontageCasement.QCasementOwnerPrepare(
                MinWidth, MinHeight,
                (lFrontageWidth, lFrontageHeight) => { Width = lFrontageWidth; Height = lFrontageHeight; },
                (lFrontageAbscissa, lFrontageOrdinate) =>
                {
                    WindowStartupLocation = WindowStartupLocation.Manual;
                    Left = lFrontageAbscissa;
                    Top = lFrontageOrdinate;
                });
        }
        void PFrontageAboutHandle(object lFrontageModel) =>
            PFrontageFrameShow(new PSColophonWindow(), lFrontageCasement, QCasementKind.QCasementAboutFrame,
                lFrontageModel);
        void PFrontageDiagnosticHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSDiagnosisWindow(), lFrontageCasement, QCasementKind.QCasementDiagnosticFrame,
                lFrontageModel);
        void PFrontagePromptHandle(object lFrontageModel) =>
            PFrontageFrameShow(new PSMissiveWindow(), lFrontageCasement, QCasementKind.QCasementPromptFrame,
                lFrontageModel);
        void PFrontageJournalHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSLogWindow(), lFrontageCasement, QCasementKind.QCasementJournalFrame,
                lFrontageModel);
        void PFrontageChordHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSKeymapWindow(), lFrontageCasement, QCasementKind.QCasementChordFrame,
                lFrontageModel);
        void PFrontageOptionHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSTroupeWindow(), lFrontageCasement, QCasementKind.QCasementOptionFrame,
                lFrontageModel);
        void PFrontageEncodingHandle(object lFrontageModel) =>
            PFrontageFrameShow(new PSKilnWindow(), lFrontageCasement, QCasementKind.QCasementEncodingFrame,
                lFrontageModel);
        void PFrontageResultHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSKilnResultFrame(), lFrontageCasement, QCasementKind.QCasementResultFrame,
                lFrontageModel);
        void PFrontageMonitorHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSSpyglassWindow(), lFrontageCasement, QCasementKind.QCasementMonitorFrame,
                lFrontageModel);
        void PFrontagePreviewHandle(object lFrontageModel) =>
            PFrontageFrameOpen(new PSLorgnetteWindow(), lFrontageCasement, QCasementKind.QCasementPreviewFrame,
                lFrontageModel);
        void PFrontageSourceHandle(object? lSender, EventArgs lFrontageEvent) =>
            lFrontageCasement.QCasementOwnerAttach(PresentationSource.FromVisual(this));
        void PFrontageLoadHandle(object lSender, RoutedEventArgs lFrontageEvent) =>
            lFrontageCasement.QCasementOwnerLoad();
        void PFrontageClosingHandle(object? lSender, CancelEventArgs lFrontageEvent) =>
            lFrontageCasement.QCasementCloseHandle(() => lFrontageEvent.Cancel = true);
        void PFrontageClosedHandle(object? lSender, EventArgs lFrontageEvent)
        {
            lFrontageCasement.QCasementShellAlteration -= PFrontageShellHandle;
            lFrontageCasement.QCasementAboutAlteration -= PFrontageAboutHandle;
            lFrontageCasement.QCasementDiagnosticAlteration -= PFrontageDiagnosticHandle;
            lFrontageCasement.QCasementPromptAlteration -= PFrontagePromptHandle;
            lFrontageCasement.QCasementJournalAlteration -= PFrontageJournalHandle;
            lFrontageCasement.QCasementChordAlteration -= PFrontageChordHandle;
            lFrontageCasement.QCasementOptionAlteration -= PFrontageOptionHandle;
            lFrontageCasement.QCasementEncodingAlteration -= PFrontageEncodingHandle;
            lFrontageCasement.QCasementResultAlteration -= PFrontageResultHandle;
            lFrontageCasement.QCasementMonitorAlteration -= PFrontageMonitorHandle;
            lFrontageCasement.QCasementPreviewAlteration -= PFrontagePreviewHandle;
            SourceInitialized -= PFrontageSourceHandle;
            Loaded -= PFrontageLoadHandle;
            Closing -= PFrontageClosingHandle;
            Closed -= PFrontageClosedHandle;
            lFrontageCasement.QCasementOwnerDetach();
        }

        lFrontageCasement.QCasementOwnerHook(Close);
        lFrontageCasement.QCasementShellAlteration += PFrontageShellHandle;
        lFrontageCasement.QCasementAboutAlteration += PFrontageAboutHandle;
        lFrontageCasement.QCasementDiagnosticAlteration += PFrontageDiagnosticHandle;
        lFrontageCasement.QCasementPromptAlteration += PFrontagePromptHandle;
        lFrontageCasement.QCasementJournalAlteration += PFrontageJournalHandle;
        lFrontageCasement.QCasementChordAlteration += PFrontageChordHandle;
        lFrontageCasement.QCasementOptionAlteration += PFrontageOptionHandle;
        lFrontageCasement.QCasementEncodingAlteration += PFrontageEncodingHandle;
        lFrontageCasement.QCasementResultAlteration += PFrontageResultHandle;
        lFrontageCasement.QCasementMonitorAlteration += PFrontageMonitorHandle;
        lFrontageCasement.QCasementPreviewAlteration += PFrontagePreviewHandle;
        SourceInitialized += PFrontageSourceHandle;
        Loaded += PFrontageLoadHandle;
        Closing += PFrontageClosingHandle;
        Closed += PFrontageClosedHandle;
    }

    private void PFrontageFrameOpen(
        Window lFrontageWindow, QCasementEntrance lFrontageCasement,
        QCasementKind lFrontageKind, object lFrontageModel)
    {
        PFrontageFrameAttach(lFrontageWindow, lFrontageCasement, lFrontageKind, lFrontageModel);
        lFrontageWindow.Show();
    }

    private void PFrontageFrameShow(
        Window lFrontageWindow, QCasementEntrance lFrontageCasement,
        QCasementKind lFrontageKind, object lFrontageModel)
    {
        PFrontageFrameAttach(lFrontageWindow, lFrontageCasement, lFrontageKind, lFrontageModel);
        _ = lFrontageWindow.ShowDialog();
    }

    private void PFrontageFrameAttach(
        Window lFrontageWindow, QCasementEntrance lFrontageCasement,
        QCasementKind lFrontageKind, object lFrontageModel)
    {
        lFrontageWindow.Owner = this;
        lFrontageWindow.DataContext = lFrontageModel;
        lFrontageCasement.QCasementFramePrepare(
            lFrontageKind,
            lFrontageWindow.SizeToContent.ToString(),
            lFrontageWindow.MinWidth,
            lFrontageWindow.MinHeight,
            (lFrontageWidth, lFrontageHeight) =>
            {
                lFrontageWindow.Width = lFrontageWidth;
                lFrontageWindow.Height = lFrontageHeight;
            },
            (lFrontageAbscissa, lFrontageOrdinate) =>
            {
                lFrontageWindow.WindowStartupLocation = WindowStartupLocation.Manual;
                lFrontageWindow.Left = lFrontageAbscissa;
                lFrontageWindow.Top = lFrontageOrdinate;
            });
        void PFrontageActivateHandle() => _ = lFrontageWindow.Activate();
        void PFrontageCloseHandle() => lFrontageWindow.Close();
        void PFrontageSourceHandle(object? lSender, EventArgs lFrontageEvent) =>
            lFrontageCasement.QCasementFrameAttach(
                lFrontageKind, PresentationSource.FromVisual(lFrontageWindow), lFrontageWindow.ResizeMode.ToString());
        void PFrontageLoadHandle(object lSender, RoutedEventArgs lFrontageEvent)
        {
            lFrontageWindow.UpdateLayout();
            lFrontageCasement.QCasementFrameLoad(
                lFrontageKind,
                new QCasementMetric(
                    lFrontageWindow.MinWidth, lFrontageWindow.MinHeight,
                    lFrontageWindow.MaxWidth, lFrontageWindow.MaxHeight,
                    FocusManager.GetFocusedElement(lFrontageWindow)),
                lFrontageHeight => lFrontageWindow.MaxHeight = lFrontageHeight,
                () => _ = lFrontageWindow.MoveFocus(new TraversalRequest(FocusNavigationDirection.First)));
        }
        void PFrontageClosingHandle(object? lSender, CancelEventArgs lFrontageEvent) =>
            lFrontageCasement.QCasementFrameSave(lFrontageKind);
        void PFrontageClosedHandle(object? lSender, EventArgs lFrontageEvent)
        {
            lFrontageWindow.SourceInitialized -= PFrontageSourceHandle;
            lFrontageWindow.Loaded -= PFrontageLoadHandle;
            lFrontageWindow.Closing -= PFrontageClosingHandle;
            lFrontageWindow.Closed -= PFrontageClosedHandle;
            lFrontageCasement.QCasementFrameDetach(lFrontageKind);
        }

        lFrontageCasement.QCasementFrameHook(lFrontageKind, PFrontageActivateHandle, PFrontageCloseHandle);
        lFrontageWindow.SourceInitialized += PFrontageSourceHandle;
        lFrontageWindow.Loaded += PFrontageLoadHandle;
        lFrontageWindow.Closing += PFrontageClosingHandle;
        lFrontageWindow.Closed += PFrontageClosedHandle;
    }

    private void PFrontageDropCheck(object lSender, DragEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageDropCheck(
            DataContext,
            () => { lFrontageEvent.Effects = DragDropEffects.None; lFrontageEvent.Handled = true; });

    private void PFrontageKeyCheck(object lSender, KeyEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageKeyCheck(
            DataContext,
            lFrontageEvent.Key.ToString(),
            () => { lFrontageEvent.Handled = true; });

    private void PFrontageGestureCancel(object? lSender, EventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageGestureCancel(DataContext);

    private void PFrontageDragHandle(object lSender, DragEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageDragHandle(
            DataContext,
            lFrontageEvent.Data.GetData(DataFormats.FileDrop),
            lFrontageEvent.AllowedEffects.ToString(),
            lFrontageEvent.Handled,
            () => { lFrontageEvent.Effects = DragDropEffects.Copy; lFrontageEvent.Handled = true; },
            () => { lFrontageEvent.Effects = DragDropEffects.None; lFrontageEvent.Handled = true; });

    private void PFrontageDropHandle(object lSender, DragEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageDropHandle(
            DataContext,
            lFrontageEvent.Data.GetData(DataFormats.FileDrop),
            lFrontageEvent.AllowedEffects.ToString(),
            lFrontageEvent.Handled,
            () => { lFrontageEvent.Effects = DragDropEffects.Copy; lFrontageEvent.Handled = true; },
            () => { lFrontageEvent.Effects = DragDropEffects.None; lFrontageEvent.Handled = true; });

    private void PFrontageKeyHandle(object lSender, KeyEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageKeyHandle(
            DataContext,
            lFrontageEvent.Handled,
            lFrontageEvent.IsRepeat,
            IsActive,
            lFrontageEvent.Key.ToString(),
            lFrontageEvent.SystemKey.ToString(),
            Keyboard.Modifiers.ToString(),
            () => { lFrontageEvent.Handled = true; });

    private void PFrontageInputAdd(object lSender, KeyboardFocusChangedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageInputAdd(DataContext, lSender);

    private void PFrontageInputRemove(object lSender, KeyboardFocusChangedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageInputRemove(DataContext, lSender);

    private void PFrontageUnloadHandle(object lSender, RoutedEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontageInputClear(DataContext, lSender);

    private void PFrontagePressHandle(object lSender, MouseButtonEventArgs lFrontageEvent) =>
        QFrontageEntrance.QFrontagePressHandle(DataContext);
}

using System.Windows;
using System.Windows.Threading;
using Cadroue.Capsule;
using Cadroue.Deportment;
using Cadroue.Veneer;

namespace Cadroue.Overture;

internal static class LOverture
{
    [STAThread]
    private static int Main(string[] lOvertureArgument)
    {
        Application lOvertureApplication = new()
        {
            ShutdownMode = ShutdownMode.OnMainWindowClose,
            Resources =
            {
                MergedDictionaries =
                {
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Pigment/PPigment.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PButton.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PCheckbox.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PDropdown.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PPanel.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PScrollbar.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PTextbox.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Tailor/PSlider.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Joinery/PTool.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Joinery/PRadio.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Joinery/PMenu.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Emblem/PEmblem.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Mirage/PMirage.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Porch/Toolbar/PToolbar.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Wing/Sensor/PSensorSweep.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Cabin/Roster/PRosterTheme.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSField.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSCasement.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri(
                            "/Cadroue.Veneer;component/Annex/Casement/PSCasementButton.xaml",
                            UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSHeadline.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSFooter.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSSubwindow.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri("/Cadroue.Veneer;component/Annex/Casement/PSSheet.xaml", UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri(
                            "/Cadroue.Veneer;component/Annex/Diagnosis/PSDiagnosisBadge.xaml",
                            UriKind.Relative),
                    },
                    new ResourceDictionary
                    {
                        Source = new Uri(
                            "/Cadroue.Veneer;component/Annex/Diagnosis/PSDiagnosisFeature.xaml",
                            UriKind.Relative),
                    },
                },
            },
        };

        PFrontageWindow lOvertureWindow = new();
        lOvertureApplication.MainWindow = lOvertureWindow;
        DispatcherSynchronizationContext lOvertureContext = new(lOvertureApplication.Dispatcher);
        SynchronizationContext.SetSynchronizationContext(lOvertureContext);
        _ = new QIgnitionEntrance(
            new QIgnitionOrder(lOvertureArgument, System.Reflection.Assembly.GetExecutingAssembly().GetName().Version),
            new LIgnitionPlan("cadroue_stagedoor.dll"),
            lOvertureContext,
            lOvertureWindow.PFrontageAttach,
            lOvertureWindow.Show,
            lOvertureApplication.Run,
            out int lOvertureExit);
        return lOvertureExit;
    }
}

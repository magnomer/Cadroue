using System.ComponentModel;
using System.Diagnostics;

string[] lFoyerManifest;
try
{
    lFoyerManifest = File.ReadAllLines(Path.Combine(AppContext.BaseDirectory, "Cadroue.media.txt"));
}
catch (IOException)
{
    return 1;
}
catch (UnauthorizedAccessException)
{
    return 1;
}

string? lFoyerProgram = null;
foreach (string lFoyerLine in lFoyerManifest)
{
    if (string.IsNullOrWhiteSpace(lFoyerLine))
    {
        continue;
    }
    if (lFoyerProgram is not null)
    {
        return 1;
    }
    lFoyerProgram = lFoyerLine.Trim();
}
if (lFoyerProgram is null)
{
    return 1;
}

ProcessStartInfo lFoyerCommand = new(Path.Combine(AppContext.BaseDirectory, lFoyerProgram))
{
    UseShellExecute = false,
};
foreach (string lFoyerArgument in args)
{
    lFoyerCommand.ArgumentList.Add(lFoyerArgument);
}

try
{
    using Process? lProcess = Process.Start(lFoyerCommand);
    return lProcess is null ? 1 : 0;
}
catch (Win32Exception)
{
    return 1;
}

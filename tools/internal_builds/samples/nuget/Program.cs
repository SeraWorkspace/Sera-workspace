using SeraPlot;

string Read(string name) =>
    Environment.GetEnvironmentVariable(name) ?? throw new InvalidOperationException(name);

string[] expected =
{
    "<svg",
    "data-sp-skin=\"ledger\"",
    "window.__sp_unified__",
};

var version = Api.Version();

if (version != Read("SMOKE_VERSION"))
{
    throw new InvalidOperationException($"unexpected version {version}");
}

Api.SetTheme("ledger");

using var chart = Api
    .CallByName("bar", Read("SMOKE_BAR"))
    .Call("hover_unified", Read("SMOKE_HOVER"));

foreach (var mark in expected)
{
    if (!chart.Html.Contains(mark))
    {
        throw new InvalidOperationException($"{mark} is missing");
    }
}

Console.WriteLine($"ok {version}");

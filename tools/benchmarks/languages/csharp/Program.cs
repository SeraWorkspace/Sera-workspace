using System.Diagnostics;
using System.Text.Json;
using SeraPlot;

var folder = args[0];
var warmup = int.Parse(args[1]);
var repeat = int.Parse(args[2]);

(double, T) Timed<T>(Func<T> run)
{
    var started = Stopwatch.GetTimestamp();
    var result = run();

    return (Stopwatch.GetElapsedTime(started).TotalMilliseconds, result);
}

Dictionary<string, List<double>> Measure(string path)
{
    var chart = Path.GetFileNameWithoutExtension(path).Split('-')[0];
    var values = JsonSerializer.Deserialize<Dictionary<string, object>>(File.ReadAllText(path));

    var stages = new Dictionary<string, List<double>>
    {
        ["encode"] = new(),
        ["call"] = new(),
    };

    for (var turn = -warmup; turn < repeat; turn++)
    {
        var (encode, text) = Timed(() => JsonSerializer.Serialize(values));
        var (call, _) = Timed(() => Api.CallByName(chart, text).Html);

        if (turn < 0) continue;

        stages["encode"].Add(encode);
        stages["call"].Add(call);
    }

    return stages;
}

var results = Directory
    .GetFiles(folder, "*.json")
    .ToDictionary(path => Path.GetFileNameWithoutExtension(path), Measure);

Console.WriteLine(JsonSerializer.Serialize(results));

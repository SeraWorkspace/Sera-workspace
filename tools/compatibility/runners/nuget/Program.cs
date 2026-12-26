using SeraPlot;

const string Cases = "cases.tsv";
const string Outputs = "sortie été 東京";
const string Svg = "@svg";

static void Draw(string[] fields, string target)
{
    using var chart = Api.CallByName(fields[1], fields[2]);

    for (var at = 3; at < fields.Length; at += 2)
    {
        if (fields[at] == Svg)
        {
            File.WriteAllText(target, chart.ToSvg());
            return;
        }

        chart.Call(fields[at], fields[at + 1]);
    }

    chart.Save(target);
}

foreach (var line in File.ReadAllLines(Cases))
{
    var fields = line.Split('\t');
    var target = Path.Combine(Outputs, fields[0]);

    try
    {
        Draw(fields, $"{target}.html");
    }
    catch (Exception error)
    {
        File.WriteAllText($"{target}.error", error.ToString());
    }
}

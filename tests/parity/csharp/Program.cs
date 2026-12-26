using System.Reflection;
using System.Text.Json;
using System.Text.Json.Nodes;
using SeraPlot;

var reference = JsonNode.Parse(File.ReadAllText(args[0]))!;
var manifest = reference["manifest"]!;
var outputs = new Dictionary<string, string>();
var errors = new Dictionary<string, string>();

foreach (var item in reference["cases"]!.AsArray())
{
    if (item!["panic"]?.GetValue<bool>() == true) continue;

    var id = item["id"]!.GetValue<string>();

    try
    {
        outputs[id] = item["kind"]!.GetValue<string>() == "family"
            ? Render.Family(item)
            : Render.Method(item, outputs);
    }
    catch (Exception error)
    {
        errors[id] = (error.InnerException ?? error).Message;
    }
}

var results = new JsonObject
{
    ["language"] = "csharp",
    ["manifest"] = JsonNode.Parse(Api.Call("api_manifest", "{}").Html),
    ["typed"] = Render.Typed(manifest),
    ["outputs"] = JsonSerializer.SerializeToNode(outputs),
    ["errors"] = JsonSerializer.SerializeToNode(errors),
};

File.WriteAllText(args[1], results.ToJsonString());
Console.WriteLine($"csharp: {outputs.Count} rendered, {errors.Count} errors");

static class Render
{
    const string ChartRef = "$chart";

    public static string Pascal(string snake) =>
        string.Concat(snake.Split('_', StringSplitOptions.RemoveEmptyEntries)
            .Select(word => char.ToUpperInvariant(word[0]) + word[1..]));

    public static string Camel(string snake)
    {
        var pascal = Pascal(snake);
        return pascal.Length == 0 ? pascal : char.ToLowerInvariant(pascal[0]) + pascal[1..];
    }

    public static string Family(JsonNode item)
    {
        var factory = typeof(Charts).GetMethod(Pascal(item["name"]!.GetValue<string>()))!;
        var chart = (Chart)factory.Invoke(null, new object?[] { item["args"] })!;

        return chart.Html;
    }

    public static string Method(JsonNode item, Dictionary<string, string> outputs)
    {
        var name = item["name"]!.GetValue<string>();
        var args = item["args"]!.AsObject();
        var chart = new Chart(outputs[item["base"]!.GetValue<string>()]);

        var method = typeof(Chart).GetMethods()
            .Single(m => m.Name == Pascal(name) && m.ReturnType == typeof(Chart));

        var values = method.GetParameters()
            .Select(parameter => Argument(parameter, args, outputs))
            .ToArray();

        return ((Chart)method.Invoke(chart, values)!).Html;
    }

    static object? Argument(
        ParameterInfo parameter,
        JsonObject args,
        Dictionary<string, string> outputs)
    {
        var node = args.FirstOrDefault(pair => Camel(pair.Key) == parameter.Name).Value;

        if (node is null) return parameter.HasDefaultValue ? parameter.DefaultValue : null;

        if (node is JsonObject reference && reference[ChartRef] is JsonNode target)
        {
            return new Chart(outputs[target.GetValue<string>()]);
        }

        return node.Deserialize(parameter.ParameterType);
    }

    public static JsonObject Typed(JsonNode manifest)
    {
        var names = manifest["chart_methods"]!.AsArray()
            .Where(spec => spec!["dispatch"]!.GetValue<bool>())
            .SelectMany(spec => spec!["aliases"]!.AsArray()
                .Select(alias => alias!.GetValue<string>())
                .Prepend(spec["name"]!.GetValue<string>()))
            .Select(Pascal)
            .Distinct()
            .ToList();

        var members = typeof(Chart).GetMembers().Select(m => m.Name).ToHashSet();
        var missing = names.Where(name => !members.Contains(name)).ToList();

        return new JsonObject
        {
            ["expected"] = names.Count,
            ["missing"] = JsonSerializer.SerializeToNode(missing),
        };
    }
}

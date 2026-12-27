using System.Text.Json;

namespace SeraPlot;

public sealed class SeraPlotException : InvalidOperationException
{
    private SeraPlotException(JsonElement fields) : base(Text(fields, "message", "problem"))
    {
        Code = Text(fields, "code");
        Name = Text(fields, "class");
        Function = Text(fields, "function");
        Variant = Text(fields, "variant");
        Argument = Text(fields, "argument");
        Problem = Text(fields, "problem");
        Received = Text(fields, "received");
        Expected = Text(fields, "expected");
        Fix = Text(fields, "fix");
        Choices = Items(fields, "choices", item => item.GetString() ?? string.Empty);
        Others = Items(fields, "others", item => new SeraPlotException(item));
    }

    public string Code { get; }

    public string Name { get; }

    public string Function { get; }

    public string Variant { get; }

    public string Argument { get; }

    public string Problem { get; }

    public string Received { get; }

    public string Expected { get; }

    public string Fix { get; }

    public IReadOnlyList<string> Choices { get; }

    public IReadOnlyList<SeraPlotException> Others { get; }

    internal static SeraPlotException Last()
    {
        var error = Api.LastError();
        using var document = JsonDocument.Parse(error.Length > 0 ? error : "{}");

        return new SeraPlotException(document.RootElement);
    }

    private static string Text(JsonElement fields, params string[] names)
    {
        foreach (var name in names)
        {
            if (fields.TryGetProperty(name, out var field) && field.ValueKind == JsonValueKind.String)
            {
                return field.GetString() ?? string.Empty;
            }
        }

        return string.Empty;
    }

    private static IReadOnlyList<T> Items<T>(
        JsonElement fields,
        string name,
        Func<JsonElement, T> read)
    {
        if (!fields.TryGetProperty(name, out var items) || items.ValueKind != JsonValueKind.Array)
        {
            return Array.Empty<T>();
        }

        return items.EnumerateArray().Select(read).ToArray();
    }
}

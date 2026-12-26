using System.Text.Json;

namespace SeraPlot;

public sealed class SeraPlotException : InvalidOperationException
{
    private SeraPlotException(JsonElement fields) : base(Text(fields, "message"))
    {
        Code = Text(fields, "code");
        Function = Text(fields, "function");
        Variant = Text(fields, "variant");
        Argument = Text(fields, "argument");
        Received = Text(fields, "received");
        Expected = Text(fields, "expected");
        Fix = Text(fields, "fix");
        Choices = Texts(fields, "choices");
    }

    public string Code { get; }

    public string Function { get; }

    public string Variant { get; }

    public string Argument { get; }

    public string Received { get; }

    public string Expected { get; }

    public string Fix { get; }

    public IReadOnlyList<string> Choices { get; }

    internal static SeraPlotException Last()
    {
        var error = Api.LastError();
        using var document = JsonDocument.Parse(error.Length > 0 ? error : "{}");

        return new SeraPlotException(document.RootElement);
    }

    private static string Text(JsonElement fields, string name)
    {
        var known = fields.TryGetProperty(name, out var field) && field.ValueKind == JsonValueKind.String;

        return known ? field.GetString() ?? string.Empty : string.Empty;
    }

    private static IReadOnlyList<string> Texts(JsonElement fields, string name)
    {
        if (!fields.TryGetProperty(name, out var items) || items.ValueKind != JsonValueKind.Array)
        {
            return Array.Empty<string>();
        }

        return items.EnumerateArray().Select(item => item.GetString() ?? string.Empty).ToArray();
    }
}

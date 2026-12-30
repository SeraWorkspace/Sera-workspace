package smoke;

import io.github.feur25.seraplot.Api;
import io.github.feur25.seraplot.Chart;
import io.github.feur25.seraplot.Json;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Collections;
import java.util.Map;
import java.util.function.Function;

public final class Sample {

    private static final Path CASES = Paths.get("cases.tsv");

    private static final String OUTPUTS = "sortie \u00e9t\u00e9 \u6771\u4eac";

    private static final Map<String, Function<Chart, String>> EXPORTS =
            Map.of(
                    "@svg", Chart::toSvg,
                    "@info", Sample::info);

    private static String info(Chart chart) {
        String request = Json.serialize(Collections.singletonMap("html", chart.getHtml()));

        try (Chart answer = Api.call("chart_info", request)) {
            return answer.getHtml();
        }
    }

    private static void write(Path target, String text) throws IOException {
        Files.write(target, text.getBytes(StandardCharsets.UTF_8));
    }

    private static void draw(String[] fields, Path target) throws IOException {
        try (Chart chart = Api.call(fields[1], fields[2])) {
            for (int at = 3; at < fields.length; at += 2) {
                Function<Chart, String> export = EXPORTS.get(fields[at]);

                if (export != null) {
                    write(target, export.apply(chart));
                    return;
                }

                chart.call(fields[at], fields[at + 1]);
            }

            chart.save(target.toString());
        }
    }

    public static void main(String[] arguments) throws IOException {
        for (String line : Files.readAllLines(CASES, StandardCharsets.UTF_8)) {
            String[] fields = line.split("\t");

            try {
                draw(fields, Paths.get(OUTPUTS, fields[0] + ".html"));
            } catch (RuntimeException | IOException error) {
                write(Paths.get(OUTPUTS, fields[0] + ".error"), error.toString());
            }
        }
    }
}

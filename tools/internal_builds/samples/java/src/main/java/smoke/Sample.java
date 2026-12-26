package smoke;

import io.github.feur25.seraplot.Api;
import io.github.feur25.seraplot.Chart;
import java.util.List;

public final class Sample {

    private static final List<String> EXPECTED = List.of(
        "<svg",
        "data-sp-skin=\"ledger\"",
        "window.__sp_unified__"
    );

    public static void main(String[] arguments) {
        String version = Api.version();

        if (!version.equals(System.getenv("SMOKE_VERSION"))) {
            throw new IllegalStateException("unexpected version " + version);
        }

        Api.setTheme("ledger");

        try (Chart chart = Api.call("bar", System.getenv("SMOKE_BAR"))) {
            chart.call("hover_unified", System.getenv("SMOKE_HOVER"));

            for (String mark : EXPECTED) {
                if (!chart.getHtml().contains(mark)) {
                    throw new IllegalStateException(mark + " is missing");
                }
            }
        }

        System.out.println("ok " + version);
    }
}

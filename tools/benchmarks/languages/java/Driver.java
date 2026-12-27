import io.github.feur25.seraplot.Api;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.stream.Collectors;
import java.util.stream.IntStream;
import java.util.stream.Stream;

public final class Driver {

    private static double timed(Runnable run) {
        long started = System.nanoTime();

        run.run();

        return (System.nanoTime() - started) / 1e6;
    }

    private static String read(Path path) {
        try {
            return Files.readString(path);
        } catch (IOException error) {
            throw new IllegalStateException(error);
        }
    }

    private static String measure(Path path, int warmup, int repeat) {
        String name = path.getFileName().toString().replace(".json", "");
        String chart = name.split("-")[0];
        String text = read(path);

        Runnable call = () -> Api.callByName(chart, text).getHtml();

        IntStream.range(0, warmup).forEach(turn -> call.run());

        String runs = IntStream.range(0, repeat)
            .mapToObj(turn -> Double.toString(timed(call)))
            .collect(Collectors.joining(","));

        return "\"" + name + "\":{\"call\":[" + runs + "]}";
    }

    public static void main(String[] arguments) throws IOException {
        int warmup = Integer.parseInt(arguments[1]);
        int repeat = Integer.parseInt(arguments[2]);

        try (Stream<Path> files = Files.list(Path.of(arguments[0]))) {
            List<String> results = files
                .filter(path -> path.toString().endsWith(".json"))
                .map(path -> measure(path, warmup, repeat))
                .collect(Collectors.toList());

            System.out.println("{" + String.join(",", results) + "}");
        }
    }
}

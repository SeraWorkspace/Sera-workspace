package io.github.feur25.seraplot;

import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;

public final class ParityTest {

    private static final String CHART_REF = "$chart";

    private final Map<String, String> outputs = new LinkedHashMap<>();
    private final Map<String, String> errors = new LinkedHashMap<>();

    static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        for (String word : snake.split("_")) {
            if (word.isEmpty()) continue;
            out.append(out.length() == 0 ? word : Character.toUpperCase(word.charAt(0)) + word.substring(1));
        }
        return out.toString();
    }

    static boolean named(Method method, String name) {
        String camel = camel(name);
        return method.getName().equals(camel) || method.getName().equals(camel + "_");
    }

    @Test
    void everyReferenceCaseRendersThroughTheTypedApi() throws Exception {
        String referencePath = System.getenv("SERA_PARITY_REFERENCE");
        assumeTrue(referencePath != null, "SERA_PARITY_REFERENCE is not set");

        String text = new String(Files.readAllBytes(Paths.get(referencePath)), StandardCharsets.UTF_8);
        Map<?, ?> reference = (Map<?, ?>) Json.parse(text);
        Map<?, ?> manifest = (Map<?, ?>) reference.get("manifest");
        Map<String, Map<?, ?>> specs = specs(manifest);

        for (Object entry : (List<?>) reference.get("cases")) {
            Map<?, ?> item = (Map<?, ?>) entry;
            if (Boolean.TRUE.equals(item.get("panic"))) continue;

            String id = (String) item.get("id");

            try {
                outputs.put(id, "family".equals(item.get("kind")) ? family(item) : method(item, specs));
            } catch (Exception error) {
                Throwable cause = error.getCause() == null ? error : error.getCause();
                errors.put(id, String.valueOf(cause));
            }
        }

        Map<String, Object> results = new LinkedHashMap<>();
        results.put("language", "java");
        results.put("manifest", Json.parse(Api.call("api_manifest", "{}").getHtml()));
        results.put("typed", typed(manifest));
        results.put("outputs", outputs);
        results.put("errors", errors);

        String out = System.getenv("SERA_PARITY_RESULTS");
        Files.write(Paths.get(out), Json.serialize(results).getBytes(StandardCharsets.UTF_8));
        System.out.println("java: " + outputs.size() + " rendered, " + errors.size() + " errors");
    }

    private static Map<String, Map<?, ?>> specs(Map<?, ?> manifest) {
        Map<String, Map<?, ?>> byName = new LinkedHashMap<>();
        for (Object entry : (List<?>) manifest.get("chart_methods")) {
            Map<?, ?> spec = (Map<?, ?>) entry;
            byName.put((String) spec.get("name"), spec);
            for (Object alias : (List<?>) spec.get("aliases")) byName.put((String) alias, spec);
        }
        return byName;
    }

    private String family(Map<?, ?> item) throws Exception {
        String name = (String) item.get("name");
        for (Method method : Charts.class.getMethods()) {
            if (named(method, name) && method.getParameterTypes()[0] == Map.class) {
                return ((Chart) method.invoke(null, item.get("args"))).getHtml();
            }
        }
        throw new IllegalStateException("no Charts factory for " + name);
    }

    private String method(Map<?, ?> item, Map<String, Map<?, ?>> specs) throws Exception {
        String name = (String) item.get("name");
        Map<?, ?> args = (Map<?, ?>) item.get("args");
        List<?> params = (List<?>) specs.get(name).get("params");

        int arity = 0;
        for (int i = 0; i < params.size(); i++) {
            Map<?, ?> param = (Map<?, ?>) params.get(i);
            if (Boolean.TRUE.equals(param.get("required")) || args.containsKey(param.get("name"))) arity = i + 1;
        }

        for (Method method : ChartMethods.class.getMethods()) {
            if (!named(method, name) || method.getParameterCount() != arity) continue;

            Object[] values = new Object[arity];
            Class<?>[] types = method.getParameterTypes();
            for (int i = 0; i < arity; i++) {
                Object raw = args.get(((Map<?, ?>) params.get(i)).get("name"));
                values[i] = convert(raw, types[i]);
            }

            Chart chart = new Chart(outputs.get((String) item.get("base")));
            return ((Chart) method.invoke(chart, values)).getHtml();
        }
        throw new IllegalStateException("no typed method " + name + "/" + arity);
    }

    private Object convert(Object raw, Class<?> type) {
        if (raw == null) return null;
        if (raw instanceof Map && ((Map<?, ?>) raw).containsKey(CHART_REF)) {
            return new Chart(outputs.get((String) ((Map<?, ?>) raw).get(CHART_REF)));
        }
        if (type == double.class || type == Double.class) return ((Number) raw).doubleValue();
        if (type == int.class || type == Integer.class) return ((Number) raw).intValue();
        if (type == boolean.class || type == Boolean.class) return raw;
        if (type == String.class) return raw;
        if (type == double[].class) return ((List<?>) raw).stream().mapToDouble(v -> ((Number) v).doubleValue()).toArray();
        if (type == int[].class) return ((List<?>) raw).stream().mapToInt(v -> ((Number) v).intValue()).toArray();
        if (type == double[][].class) {
            List<?> rows = (List<?>) raw;
            double[][] out = new double[rows.size()][];
            for (int i = 0; i < out.length; i++) out[i] = (double[]) convert(rows.get(i), double[].class);
            return out;
        }
        if (type == List.class) return new ArrayList<>((List<?>) raw);
        return raw;
    }

    private static Map<String, Object> typed(Map<?, ?> manifest) {
        Set<String> names = new LinkedHashSet<>();
        for (Object entry : (List<?>) manifest.get("chart_methods")) {
            Map<?, ?> spec = (Map<?, ?>) entry;
            if (!Boolean.TRUE.equals(spec.get("dispatch"))) continue;
            names.add((String) spec.get("name"));
            for (Object alias : (List<?>) spec.get("aliases")) names.add((String) alias);
        }

        Set<String> present = new LinkedHashSet<>();
        for (Method method : Chart.class.getMethods()) present.add(method.getName());

        List<String> missing = new ArrayList<>();
        for (String name : names) {
            if (!present.contains(camel(name)) && !present.contains(camel(name) + "_")) missing.add(name);
        }

        Map<String, Object> out = new LinkedHashMap<>();
        out.put("expected", names.size());
        out.put("missing", missing);
        return out;
    }
}

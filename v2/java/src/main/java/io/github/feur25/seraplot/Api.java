package io.github.feur25.seraplot;

import com.sun.jna.Native;
import com.sun.jna.Pointer;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public final class Api {
    static {
        System.setProperty("jna.encoding", "UTF-8");
    }

    private static final SeraPlotNative N = loadNative();

    private Api() {
    }

    private static SeraPlotNative loadNative() {
        try {
            return Native.load("seraplot", SeraPlotNative.class);
        } catch (UnsatisfiedLinkError e) {
            String msg = e.getMessage();
            if (msg != null && msg.contains("static TLS block")) {
                throw new UnsatisfiedLinkError("SeraPlot native library failed to load because of a "
                    + "known glibc limitation when a shared library with thread-local storage is "
                    + "loaded via dlopen (as JNA does) instead of at process startup. Relaunch the "
                    + "JVM with GLIBC_TUNABLES=glibc.rtld.optional_static_tls=0x1000 set in the "
                    + "environment. Original error: " + msg);
            }
            throw e;
        }
    }

    static String call(Pointer ptr) {
        if (ptr == null) return "";
        String r = ptr.getString(0, "UTF-8");
        N.seraplot_free(ptr);
        return r == null ? "" : r;
    }

    public static Chart callByName(String name, String json) {
        Pointer drawn = N.sera_call(name, json);
        if (drawn == null) throw SeraPlotException.last();
        return new Chart(call(drawn));
    }

    public static String lastError() {
        return call(N.sera_last_error());
    }

    public static String list() {
        return call(N.sera_list());
    }

    public static String version() {
        return call(N.sera_version());
    }

    public static String params(String chart, String variant) {
        return call(N.sera_params_json(chart, variant));
    }

    public static String requiredParams(String chart, String variant) {
        return call(N.sera_required_params_json(chart, variant));
    }

    public static String chartVariants() {
        return call(N.sera_chart_variants_json());
    }

    public static String chartThemes() {
        return call(N.sera_chart_themes_json());
    }

    public static String scenes3d() {
        return call(N.sera_scenes3d_json());
    }

    public static String docs() {
        return call(N.sera_docs_json());
    }

    public static String themes() {
        return call(N.sera_themes_list());
    }

    public static void setTheme(String name) {
        N.sera_set_theme(name);
        if (!lastError().isEmpty()) throw SeraPlotException.last();
    }

    public static void setBackground(String color) {
        N.sera_set_bg(color);
    }

    public static void resetBackground() {
        N.sera_reset_bg();
    }

    public static String demos() {
        return call(N.sera_demos_list());
    }

    public static String demoCode(String name, String variant) {
        return call(N.sera_demo_code(name, variant));
    }

    public static String chartAliases() {
        return call(N.sera_chart_aliases_json());
    }

    public static boolean aliasAdd(String method, String alias) {
        return N.sera_alias_add(method, alias);
    }

    public static boolean aliasRemove(String method, String alias) {
        return N.sera_alias_remove(method, alias);
    }

    public static void aliasReset() {
        N.sera_alias_reset();
    }

    public static String aliasList() {
        return call(N.sera_alias_list());
    }

    public static String aliasResolve(String name) {
        return call(N.sera_alias_resolve(name));
    }

    public static String aliasSave(String path) {
        return call(N.sera_alias_save(path));
    }

    public static boolean aliasLoad(String path) {
        return N.sera_alias_load(path);
    }

    public static boolean aliasLoadJson(String json) {
        return N.sera_alias_load_json(json);
    }

    static String pulseCall(String html, String name, String json) {
        String raw = call(N.sera_pulse_call(html, name, json));
        Object parsed = Json.parse(raw);
        Map<?, ?> root = parsed instanceof Map ? (Map<?, ?>) parsed : new LinkedHashMap<>();
        if (Boolean.TRUE.equals(root.get("ok"))) {
            Object result = root.get("result");
            return result == null ? "{}" : Json.serialize(result);
        }
        Object error = root.get("error");
        throw new SeraPulseException(error == null ? "seraplot pulse: unknown error" : error.toString());
    }

    private static String toCamelCase(String snake) {
        StringBuilder sb = new StringBuilder();
        boolean upperNext = false;
        for (String part : snake.split("_")) {
            if (part.isEmpty()) continue;
            if (!upperNext) {
                sb.append(Character.toLowerCase(part.charAt(0)));
                upperNext = true;
            } else {
                sb.append(Character.toUpperCase(part.charAt(0)));
            }
            if (part.length() > 1) sb.append(part.substring(1));
        }
        return sb.toString();
    }

    private static Map<String, String> buildNames() {
        Map<String, String> map = new LinkedHashMap<>();
        Object registered = Json.parse(list());
        if (registered instanceof List) {
            for (Object name : (List<?>) registered) map.put(toCamelCase(String.valueOf(name)), String.valueOf(name));
        }
        for (Pair<String, String> pair : Json.parsePairs(chartAliases())) {
            map.put(toCamelCase(pair.getFirst()), pair.getSecond());
        }
        return map;
    }

    private static volatile Map<String, String> namesCache;

    public static Map<String, String> names() {
        if (namesCache == null) namesCache = buildNames();
        return namesCache;
    }

    public static Chart call(String name, String json) {
        String canonical = names().getOrDefault(name, name);
        return callByName(canonical, json);
    }

    static Pointer chartFromHtml(String html) {
        return N.sera_chart_from_html(html);
    }

    static String chartHtml(Pointer chart) {
        return call(N.sera_chart_html(chart));
    }

    static void chartFree(Pointer chart) {
        N.sera_chart_free(chart);
    }

    static String chartToSvg(Pointer chart) {
        Pointer ptr = N.sera_chart_to_svg(chart);
        return ptr == null ? "" : call(ptr);
    }

    static Pointer chartCall(Pointer chart, String method, String argsJson) {
        return N.sera_chart_call(chart, method, argsJson);
    }

    public static String chartMethods() {
        return call(N.sera_chart_methods_json());
    }

    private static Map<String, String> buildChartMethodNames() {
        Map<String, String> map = new LinkedHashMap<>();
        Object methods = Json.parse(chartMethods());
        if (methods instanceof List) {
            for (Object name : (List<?>) methods) map.put(toCamelCase(String.valueOf(name)), String.valueOf(name));
        }
        return map;
    }

    private static volatile Map<String, String> chartMethodNamesCache;

    static Map<String, String> chartMethodNames() {
        if (chartMethodNamesCache == null) chartMethodNamesCache = buildChartMethodNames();
        return chartMethodNamesCache;
    }
}

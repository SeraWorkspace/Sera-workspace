package io.github.feur25.seraplot;

import com.sun.jna.Pointer;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.LinkedHashMap;
import java.util.Map;

public final class Chart extends ChartMethods implements AutoCloseable {

    private String html;
    private Pointer handle;
    private boolean closed;

    public Chart(String html) {
        this.html = html;
    }

    public String getHtml() {
        if (handle != null) html = Api.chartHtml(handle);
        return html == null ? "" : html;
    }

    public void save(String path) {
        try {
            Files.write(Paths.get(path), getHtml().getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    @Override
    public String toString() {
        return getHtml();
    }

    public Chart call(String name, String argsJson) {
        String resolved = Api.chartMethodNames().getOrDefault(name, name);
        if (handle == null) handle = Api.chartFromHtml(html == null ? "" : html);
        Pointer updated = Api.chartCall(handle, resolved, argsJson);
        if (updated == null) throw new IllegalStateException("Methode chart inconnue : " + name);
        Api.chartFree(handle);
        handle = updated;
        html = null;
        return this;
    }

    public Chart call(String name) {
        return call(name, "{}");
    }

    @Override
    protected Chart dispatch(String name, Map<String, Object> args) {
        return call(name, Json.serialize(args));
    }

    public String toSvg() {
        boolean owned = handle == null;
        Pointer target = owned ? Api.chartFromHtml(html == null ? "" : html) : handle;
        String svg = Api.chartToSvg(target);
        if (owned) Api.chartFree(target);
        return svg;
    }

    @Override
    public void close() {
        if (closed) return;
        if (handle != null) Api.chartFree(handle);
        handle = null;
        closed = true;
    }

    public Chart record(String path) {
        Api.pulseCall(getHtml(), "record", Json.serialize(singleton("path", path)));
        return this;
    }

    public Chart stopRecord() {
        Api.pulseCall(getHtml(), "stop_record", "{}");
        return this;
    }

    public Chart push(int[] indices, double[] x, double[] y) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("indices", indices);
        args.put("x", x);
        if (y != null) args.put("y", y);
        Api.pulseCall(getHtml(), "push", Json.serialize(args));
        return this;
    }

    public Chart push(int[] indices, double[] x) {
        return push(indices, x, null);
    }

    public Chart pushVector(int[] indices, double[][] components) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("indices", indices);
        args.put("components", components);
        Api.pulseCall(getHtml(), "push_vector", Json.serialize(args));
        return this;
    }

    public Chart exportStandalone(String htmlPath, String splsPath) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("html_path", htmlPath);
        args.put("spls_path", splsPath);
        Api.pulseCall(getHtml(), "export_standalone", Json.serialize(args));
        return this;
    }

    public Chart exportGif(String gifPath, String splsPath, Map<String, Object> options) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("gif_path", gifPath);
        args.put("spls_path", splsPath);
        if (options != null) args.putAll(options);
        Api.pulseCall(getHtml(), "export_gif", Json.serialize(args));
        return this;
    }

    public Chart exportGif(String gifPath, String splsPath) {
        return exportGif(gifPath, splsPath, null);
    }

    public int gifFrameCount(String splsPath) {
        String result = Api.pulseCall(getHtml(), "gif_frame_count", Json.serialize(singleton("spls_path", splsPath)));
        Object parsed = Json.parse(result);
        Map<?, ?> obj = parsed instanceof Map ? (Map<?, ?>) parsed : new LinkedHashMap<>();
        return ((Number) obj.get("frame_count")).intValue();
    }

    public Chart gifPreviewFrame(String splsPath, int frameIndex, String pngPath, Map<String, Object> options) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("spls_path", splsPath);
        args.put("frame_index", frameIndex);
        args.put("png_path", pngPath);
        if (options != null) args.putAll(options);
        Api.pulseCall(getHtml(), "gif_preview_frame", Json.serialize(args));
        return this;
    }

    public Chart gifPreviewFrame(String splsPath, int frameIndex, String pngPath) {
        return gifPreviewFrame(splsPath, frameIndex, pngPath, null);
    }

    public Chart exportVideo(String videoPath, String splsPath, String format, int fps, Map<String, Object> options) {
        Map<String, Object> args = new LinkedHashMap<>();
        args.put("video_path", videoPath);
        args.put("spls_path", splsPath);
        args.put("format", format);
        args.put("fps", fps);
        if (options != null) args.putAll(options);
        Api.pulseCall(getHtml(), "export_video", Json.serialize(args));
        return this;
    }

    public Chart exportVideo(String videoPath, String splsPath) {
        return exportVideo(videoPath, splsPath, "mp4", 30, null);
    }

    private static Map<String, Object> singleton(String key, Object value) {
        Map<String, Object> map = new LinkedHashMap<>();
        map.put(key, value);
        return map;
    }
}

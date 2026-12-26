package io.github.feur25.seraplot;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public abstract class ChartMethods {

    protected abstract Chart dispatch(String name, Map<String, Object> args);

    private static Map<String, Object> args() {
        return new LinkedHashMap<>();
    }

    private static Map<String, Object> put(Map<String, Object> args, String key, Object value) {
        if (value != null) args.put(key, value);
        return args;
    }

    public Chart a11y() {
        Map<String, Object> args = args();
        return dispatch("a11y", args);
    }

    public Chart a11y(String title) {
        Map<String, Object> args = args();
        put(args, "title", title);
        return dispatch("a11y", args);
    }

    public Chart a11y(String title, String desc) {
        Map<String, Object> args = args();
        put(args, "title", title);
        put(args, "desc", desc);
        return dispatch("a11y", args);
    }

    public Chart accessibility() {
        Map<String, Object> args = args();
        return dispatch("accessibility", args);
    }

    public Chart accessibility(String title) {
        Map<String, Object> args = args();
        put(args, "title", title);
        return dispatch("accessibility", args);
    }

    public Chart accessibility(String title, String desc) {
        Map<String, Object> args = args();
        put(args, "title", title);
        put(args, "desc", desc);
        return dispatch("accessibility", args);
    }

    public Chart aria() {
        Map<String, Object> args = args();
        return dispatch("aria", args);
    }

    public Chart aria(String title) {
        Map<String, Object> args = args();
        put(args, "title", title);
        return dispatch("aria", args);
    }

    public Chart aria(String title, String desc) {
        Map<String, Object> args = args();
        put(args, "title", title);
        put(args, "desc", desc);
        return dispatch("aria", args);
    }

    public Chart addMedia(String kind, String src) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("add_media", args);
    }

    public Chart addMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy, Boolean draggable) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        put(args, "draggable", draggable);
        return dispatch("add_media", args);
    }

    public Chart addImage(String kind, String src) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("add_image", args);
    }

    public Chart addImage(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy, Boolean draggable) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        put(args, "draggable", draggable);
        return dispatch("add_image", args);
    }

    public Chart attachMedia(String kind, String src) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("attach_media", args);
    }

    public Chart attachMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy, Boolean draggable) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        put(args, "draggable", draggable);
        return dispatch("attach_media", args);
    }

    public Chart media(String kind, String src) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("media", args);
    }

    public Chart media(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy, Boolean draggable) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        put(args, "draggable", draggable);
        return dispatch("media", args);
    }

    public Chart overlayMedia(String kind, String src) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("overlay_media", args);
    }

    public Chart overlayMedia(String kind, String src, Double x, Double y, Double width, Double height, String shape, Double opacity, String anchor, String position, Double dx, Double dy, Boolean draggable) {
        Map<String, Object> args = args();
        put(args, "kind", kind);
        put(args, "src", src);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "width", width);
        put(args, "height", height);
        put(args, "shape", shape);
        put(args, "opacity", opacity);
        put(args, "anchor", anchor);
        put(args, "position", position);
        put(args, "dx", dx);
        put(args, "dy", dy);
        put(args, "draggable", draggable);
        return dispatch("overlay_media", args);
    }

    public Chart animate() {
        Map<String, Object> args = args();
        return dispatch("animate", args);
    }

    public Chart animate(Integer duration) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        return dispatch("animate", args);
    }

    public Chart animation() {
        Map<String, Object> args = args();
        return dispatch("animation", args);
    }

    public Chart animation(Integer duration) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        return dispatch("animation", args);
    }

    public Chart annotateGap(int idx1, int idx2) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        return dispatch("annotate_gap", args);
    }

    public Chart annotateGap(int idx1, int idx2, String color) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        put(args, "color", color);
        return dispatch("annotate_gap", args);
    }

    public Chart bracketDiff(int idx1, int idx2) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        return dispatch("bracket_diff", args);
    }

    public Chart bracketDiff(int idx1, int idx2, String color) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        put(args, "color", color);
        return dispatch("bracket_diff", args);
    }

    public Chart compareBars(int idx1, int idx2) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        return dispatch("compare_bars", args);
    }

    public Chart compareBars(int idx1, int idx2, String color) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        put(args, "color", color);
        return dispatch("compare_bars", args);
    }

    public Chart deltaBracket(int idx1, int idx2) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        return dispatch("delta_bracket", args);
    }

    public Chart deltaBracket(int idx1, int idx2, String color) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        put(args, "color", color);
        return dispatch("delta_bracket", args);
    }

    public Chart gapAnnotation(int idx1, int idx2) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        return dispatch("gap_annotation", args);
    }

    public Chart gapAnnotation(int idx1, int idx2, String color) {
        Map<String, Object> args = args();
        put(args, "idx1", idx1);
        put(args, "idx2", idx2);
        put(args, "color", color);
        return dispatch("gap_annotation", args);
    }

    public Chart annotateMax() {
        Map<String, Object> args = args();
        return dispatch("annotate_max", args);
    }

    public Chart annotateMax(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("annotate_max", args);
    }

    public Chart annotateMax(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("annotate_max", args);
    }

    public Chart annMax() {
        Map<String, Object> args = args();
        return dispatch("ann_max", args);
    }

    public Chart annMax(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("ann_max", args);
    }

    public Chart annMax(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("ann_max", args);
    }

    public Chart markMax() {
        Map<String, Object> args = args();
        return dispatch("mark_max", args);
    }

    public Chart markMax(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("mark_max", args);
    }

    public Chart markMax(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("mark_max", args);
    }

    public Chart annotateMin() {
        Map<String, Object> args = args();
        return dispatch("annotate_min", args);
    }

    public Chart annotateMin(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("annotate_min", args);
    }

    public Chart annotateMin(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("annotate_min", args);
    }

    public Chart annMin() {
        Map<String, Object> args = args();
        return dispatch("ann_min", args);
    }

    public Chart annMin(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("ann_min", args);
    }

    public Chart annMin(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("ann_min", args);
    }

    public Chart markMin() {
        Map<String, Object> args = args();
        return dispatch("mark_min", args);
    }

    public Chart markMin(String label) {
        Map<String, Object> args = args();
        put(args, "label", label);
        return dispatch("mark_min", args);
    }

    public Chart markMin(String label, String color) {
        Map<String, Object> args = args();
        put(args, "label", label);
        put(args, "color", color);
        return dispatch("mark_min", args);
    }

    public Chart applyColorBindings() {
        Map<String, Object> args = args();
        return dispatch("apply_color_bindings", args);
    }

    public Chart applyBindings() {
        Map<String, Object> args = args();
        return dispatch("apply_bindings", args);
    }

    public Chart colorFromBindings() {
        Map<String, Object> args = args();
        return dispatch("color_from_bindings", args);
    }

    public Chart axisLabelAngle() {
        Map<String, Object> args = args();
        return dispatch("axis_label_angle", args);
    }

    public Chart axisLabelAngle(Integer xAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        return dispatch("axis_label_angle", args);
    }

    public Chart axisLabelAngle(Integer xAngle, Integer yAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        put(args, "y_angle", yAngle);
        return dispatch("axis_label_angle", args);
    }

    public Chart labelAngle() {
        Map<String, Object> args = args();
        return dispatch("label_angle", args);
    }

    public Chart labelAngle(Integer xAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        return dispatch("label_angle", args);
    }

    public Chart labelAngle(Integer xAngle, Integer yAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        put(args, "y_angle", yAngle);
        return dispatch("label_angle", args);
    }

    public Chart tickAngle() {
        Map<String, Object> args = args();
        return dispatch("tick_angle", args);
    }

    public Chart tickAngle(Integer xAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        return dispatch("tick_angle", args);
    }

    public Chart tickAngle(Integer xAngle, Integer yAngle) {
        Map<String, Object> args = args();
        put(args, "x_angle", xAngle);
        put(args, "y_angle", yAngle);
        return dispatch("tick_angle", args);
    }

    public Chart barGap() {
        Map<String, Object> args = args();
        return dispatch("bar_gap", args);
    }

    public Chart barGap(Double ratio) {
        Map<String, Object> args = args();
        put(args, "ratio", ratio);
        return dispatch("bar_gap", args);
    }

    public Chart gap() {
        Map<String, Object> args = args();
        return dispatch("gap", args);
    }

    public Chart gap(Double ratio) {
        Map<String, Object> args = args();
        put(args, "ratio", ratio);
        return dispatch("gap", args);
    }

    public Chart barScale(double[] factors) {
        Map<String, Object> args = args();
        put(args, "factors", factors);
        return dispatch("bar_scale", args);
    }

    public Chart barHeights(double[] factors) {
        Map<String, Object> args = args();
        put(args, "factors", factors);
        return dispatch("bar_heights", args);
    }

    public Chart scaleBars(double[] factors) {
        Map<String, Object> args = args();
        put(args, "factors", factors);
        return dispatch("scale_bars", args);
    }

    public Chart visualScale(double[] factors) {
        Map<String, Object> args = args();
        put(args, "factors", factors);
        return dispatch("visual_scale", args);
    }

    public Chart borderRadius(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("border_radius", args);
    }

    public Chart corners(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("corners", args);
    }

    public Chart radius(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("radius", args);
    }

    public Chart boxAnnotate() {
        Map<String, Object> args = args();
        return dispatch("box_annotate", args);
    }

    public Chart boxAnnotate(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("box_annotate", args);
    }

    public Chart boxplot() {
        Map<String, Object> args = args();
        return dispatch("boxplot", args);
    }

    public Chart boxplot(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("boxplot", args);
    }

    public Chart cadrage(List<String> cols) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        return dispatch("cadrage", args);
    }

    public Chart cadrage(List<String> cols, List<String> rows) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        return dispatch("cadrage", args);
    }

    public Chart cadrage(List<String> cols, List<String> rows, String color) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        put(args, "color", color);
        return dispatch("cadrage", args);
    }

    public Chart clusterFrame(List<String> cols) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        return dispatch("cluster_frame", args);
    }

    public Chart clusterFrame(List<String> cols, List<String> rows) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        return dispatch("cluster_frame", args);
    }

    public Chart clusterFrame(List<String> cols, List<String> rows, String color) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        put(args, "color", color);
        return dispatch("cluster_frame", args);
    }

    public Chart frameCols(List<String> cols) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        return dispatch("frame_cols", args);
    }

    public Chart frameCols(List<String> cols, List<String> rows) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        return dispatch("frame_cols", args);
    }

    public Chart frameCols(List<String> cols, List<String> rows, String color) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        put(args, "color", color);
        return dispatch("frame_cols", args);
    }

    public Chart highlightCols(List<String> cols) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        return dispatch("highlight_cols", args);
    }

    public Chart highlightCols(List<String> cols, List<String> rows) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        return dispatch("highlight_cols", args);
    }

    public Chart highlightCols(List<String> cols, List<String> rows, String color) {
        Map<String, Object> args = args();
        put(args, "cols", cols);
        put(args, "rows", rows);
        put(args, "color", color);
        return dispatch("highlight_cols", args);
    }

    public Chart callout(int index, String text) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        return dispatch("callout", args);
    }

    public Chart callout(int index, String text, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        put(args, "color", color);
        return dispatch("callout", args);
    }

    public Chart annotate(int index, String text) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        return dispatch("annotate", args);
    }

    public Chart annotate(int index, String text, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        put(args, "color", color);
        return dispatch("annotate", args);
    }

    public Chart flagPoint(int index, String text) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        return dispatch("flag_point", args);
    }

    public Chart flagPoint(int index, String text, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        put(args, "color", color);
        return dispatch("flag_point", args);
    }

    public Chart pointOut(int index, String text) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        return dispatch("point_out", args);
    }

    public Chart pointOut(int index, String text, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        put(args, "color", color);
        return dispatch("point_out", args);
    }

    public Chart speechBubble(int index, String text) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        return dispatch("speech_bubble", args);
    }

    public Chart speechBubble(int index, String text, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "text", text);
        put(args, "color", color);
        return dispatch("speech_bubble", args);
    }

    public Chart caption(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("caption", args);
    }

    public Chart footnote(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("footnote", args);
    }

    public Chart changePoints() {
        Map<String, Object> args = args();
        return dispatch("change_points", args);
    }

    public Chart changePoints(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("change_points", args);
    }

    public Chart changePoints(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("change_points", args);
    }

    public Chart regimeChange() {
        Map<String, Object> args = args();
        return dispatch("regime_change", args);
    }

    public Chart regimeChange(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("regime_change", args);
    }

    public Chart regimeChange(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("regime_change", args);
    }

    public Chart spikeDetector() {
        Map<String, Object> args = args();
        return dispatch("spike_detector", args);
    }

    public Chart spikeDetector(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("spike_detector", args);
    }

    public Chart spikeDetector(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("spike_detector", args);
    }

    public Chart cluster(double eps) {
        Map<String, Object> args = args();
        put(args, "eps", eps);
        return dispatch("cluster", args);
    }

    public Chart cluster(double eps, Integer minSamples) {
        Map<String, Object> args = args();
        put(args, "eps", eps);
        put(args, "min_samples", minSamples);
        return dispatch("cluster", args);
    }

    public Chart dbscan(double eps) {
        Map<String, Object> args = args();
        put(args, "eps", eps);
        return dispatch("dbscan", args);
    }

    public Chart dbscan(double eps, Integer minSamples) {
        Map<String, Object> args = args();
        put(args, "eps", eps);
        put(args, "min_samples", minSamples);
        return dispatch("dbscan", args);
    }

    public Chart colorDensity() {
        Map<String, Object> args = args();
        return dispatch("color_density", args);
    }

    public Chart densityColor() {
        Map<String, Object> args = args();
        return dispatch("density_color", args);
    }

    public Chart gradientByValue() {
        Map<String, Object> args = args();
        return dispatch("gradient_by_value", args);
    }

    public Chart colorHex(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("color_hex", args);
    }

    public Chart colorbar() {
        Map<String, Object> args = args();
        return dispatch("colorbar", args);
    }

    public Chart colorbar(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("colorbar", args);
    }

    public Chart colorLegend() {
        Map<String, Object> args = args();
        return dispatch("color_legend", args);
    }

    public Chart colorLegend(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("color_legend", args);
    }

    public Chart colorScale() {
        Map<String, Object> args = args();
        return dispatch("color_scale", args);
    }

    public Chart colorScale(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("color_scale", args);
    }

    public Chart heatLegend() {
        Map<String, Object> args = args();
        return dispatch("heat_legend", args);
    }

    public Chart heatLegend(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("heat_legend", args);
    }

    public Chart compareTicker() {
        Map<String, Object> args = args();
        return dispatch("compare_ticker", args);
    }

    public Chart cmpTicker() {
        Map<String, Object> args = args();
        return dispatch("cmp_ticker", args);
    }

    public Chart compose(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("compose", args);
    }

    public Chart compose(Chart other, String blend) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "blend", blend);
        return dispatch("compose", args);
    }

    public Chart blend(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("blend", args);
    }

    public Chart blend(Chart other, String blend) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "blend", blend);
        return dispatch("blend", args);
    }

    public Chart layerOn(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("layer_on", args);
    }

    public Chart layerOn(Chart other, String blend) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "blend", blend);
        return dispatch("layer_on", args);
    }

    public Chart overlay(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("overlay", args);
    }

    public Chart overlay(Chart other, String blend) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "blend", blend);
        return dispatch("overlay", args);
    }

    public Chart cornerRadiusBars(String radius) {
        Map<String, Object> args = args();
        put(args, "radius", radius);
        return dispatch("corner_radius_bars", args);
    }

    public Chart barRadius(String radius) {
        Map<String, Object> args = args();
        put(args, "radius", radius);
        return dispatch("bar_radius", args);
    }

    public Chart correlationBadge() {
        Map<String, Object> args = args();
        return dispatch("correlation_badge", args);
    }

    public Chart correlationBadge(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("correlation_badge", args);
    }

    public Chart corr() {
        Map<String, Object> args = args();
        return dispatch("corr", args);
    }

    public Chart corr(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("corr", args);
    }

    public Chart crosshair() {
        Map<String, Object> args = args();
        return dispatch("crosshair", args);
    }

    public Chart xhair() {
        Map<String, Object> args = args();
        return dispatch("xhair", args);
    }

    public Chart cspSafe() {
        Map<String, Object> args = args();
        return dispatch("csp_safe", args);
    }

    public Chart safeCsp() {
        Map<String, Object> args = args();
        return dispatch("safe_csp", args);
    }

    public Chart cumulativeLine() {
        Map<String, Object> args = args();
        return dispatch("cumulative_line", args);
    }

    public Chart cumulativeLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("cumulative_line", args);
    }

    public Chart cumline() {
        Map<String, Object> args = args();
        return dispatch("cumline", args);
    }

    public Chart cumline(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("cumline", args);
    }

    public Chart cutBars() {
        Map<String, Object> args = args();
        return dispatch("cut_bars", args);
    }

    public Chart cutBars(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("cut_bars", args);
    }

    public Chart cutBars(Double step, Integer gap) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        return dispatch("cut_bars", args);
    }

    public Chart cutBars(Double step, Integer gap, String color) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        put(args, "color", color);
        return dispatch("cut_bars", args);
    }

    public Chart barsCut() {
        Map<String, Object> args = args();
        return dispatch("bars_cut", args);
    }

    public Chart barsCut(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("bars_cut", args);
    }

    public Chart barsCut(Double step, Integer gap) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        return dispatch("bars_cut", args);
    }

    public Chart barsCut(Double step, Integer gap, String color) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        put(args, "color", color);
        return dispatch("bars_cut", args);
    }

    public Chart tufteBars() {
        Map<String, Object> args = args();
        return dispatch("tufte_bars", args);
    }

    public Chart tufteBars(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("tufte_bars", args);
    }

    public Chart tufteBars(Double step, Integer gap) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        return dispatch("tufte_bars", args);
    }

    public Chart tufteBars(Double step, Integer gap, String color) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        put(args, "color", color);
        return dispatch("tufte_bars", args);
    }

    public Chart unitBars() {
        Map<String, Object> args = args();
        return dispatch("unit_bars", args);
    }

    public Chart unitBars(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("unit_bars", args);
    }

    public Chart unitBars(Double step, Integer gap) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        return dispatch("unit_bars", args);
    }

    public Chart unitBars(Double step, Integer gap, String color) {
        Map<String, Object> args = args();
        put(args, "step", step);
        put(args, "gap", gap);
        put(args, "color", color);
        return dispatch("unit_bars", args);
    }

    public Chart deltaLabels() {
        Map<String, Object> args = args();
        return dispatch("delta_labels", args);
    }

    public Chart deltaLabels(String posColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        return dispatch("delta_labels", args);
    }

    public Chart deltaLabels(String posColor, String negColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        put(args, "neg_color", negColor);
        return dispatch("delta_labels", args);
    }

    public Chart deltas() {
        Map<String, Object> args = args();
        return dispatch("deltas", args);
    }

    public Chart deltas(String posColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        return dispatch("deltas", args);
    }

    public Chart deltas(String posColor, String negColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        put(args, "neg_color", negColor);
        return dispatch("deltas", args);
    }

    public Chart pctChange() {
        Map<String, Object> args = args();
        return dispatch("pct_change", args);
    }

    public Chart pctChange(String posColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        return dispatch("pct_change", args);
    }

    public Chart pctChange(String posColor, String negColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        put(args, "neg_color", negColor);
        return dispatch("pct_change", args);
    }

    public Chart desaturate() {
        Map<String, Object> args = args();
        return dispatch("desaturate", args);
    }

    public Chart desaturate(int[] indices) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        return dispatch("desaturate", args);
    }

    public Chart desaturate(int[] indices, Double factor) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "factor", factor);
        return dispatch("desaturate", args);
    }

    public Chart desat() {
        Map<String, Object> args = args();
        return dispatch("desat", args);
    }

    public Chart desat(int[] indices) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        return dispatch("desat", args);
    }

    public Chart desat(int[] indices, Double factor) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "factor", factor);
        return dispatch("desat", args);
    }

    public Chart grayscaleElements() {
        Map<String, Object> args = args();
        return dispatch("grayscale_elements", args);
    }

    public Chart grayscaleElements(int[] indices) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        return dispatch("grayscale_elements", args);
    }

    public Chart grayscaleElements(int[] indices, Double factor) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "factor", factor);
        return dispatch("grayscale_elements", args);
    }

    public Chart despine() {
        Map<String, Object> args = args();
        return dispatch("despine", args);
    }

    public Chart noSpines() {
        Map<String, Object> args = args();
        return dispatch("no_spines", args);
    }

    public Chart dev() {
        Map<String, Object> args = args();
        return dispatch("dev", args);
    }

    public Chart devmode() {
        Map<String, Object> args = args();
        return dispatch("devmode", args);
    }

    public Chart inspector() {
        Map<String, Object> args = args();
        return dispatch("inspector", args);
    }

    public Chart layoutInspector() {
        Map<String, Object> args = args();
        return dispatch("layout_inspector", args);
    }

    public Chart diffFromMean() {
        Map<String, Object> args = args();
        return dispatch("diff_from_mean", args);
    }

    public Chart diffFromMean(String posColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        return dispatch("diff_from_mean", args);
    }

    public Chart diffFromMean(String posColor, String negColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        put(args, "neg_color", negColor);
        return dispatch("diff_from_mean", args);
    }

    public Chart meanDiff() {
        Map<String, Object> args = args();
        return dispatch("mean_diff", args);
    }

    public Chart meanDiff(String posColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        return dispatch("mean_diff", args);
    }

    public Chart meanDiff(String posColor, String negColor) {
        Map<String, Object> args = args();
        put(args, "pos_color", posColor);
        put(args, "neg_color", negColor);
        return dispatch("mean_diff", args);
    }

    public Chart dimAbove(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_above", args);
    }

    public Chart dimAbove(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_above", args);
    }

    public Chart aboveThreshold(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("above_threshold", args);
    }

    public Chart aboveThreshold(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("above_threshold", args);
    }

    public Chart dimHigh(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_high", args);
    }

    public Chart dimHigh(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_high", args);
    }

    public Chart dimOver(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_over", args);
    }

    public Chart dimOver(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_over", args);
    }

    public Chart fadeAbove(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("fade_above", args);
    }

    public Chart fadeAbove(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("fade_above", args);
    }

    public Chart fadeOver(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("fade_over", args);
    }

    public Chart fadeOver(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("fade_over", args);
    }

    public Chart focusBelow(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("focus_below", args);
    }

    public Chart focusBelow(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("focus_below", args);
    }

    public Chart highlightBelow(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("highlight_below", args);
    }

    public Chart highlightBelow(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("highlight_below", args);
    }

    public Chart dimBelow(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_below", args);
    }

    public Chart dimBelow(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_below", args);
    }

    public Chart belowThreshold(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("below_threshold", args);
    }

    public Chart belowThreshold(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("below_threshold", args);
    }

    public Chart dimLow(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_low", args);
    }

    public Chart dimLow(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_low", args);
    }

    public Chart dimUnder(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("dim_under", args);
    }

    public Chart dimUnder(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("dim_under", args);
    }

    public Chart fadeBelow(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("fade_below", args);
    }

    public Chart fadeBelow(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("fade_below", args);
    }

    public Chart fadeUnder(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("fade_under", args);
    }

    public Chart fadeUnder(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("fade_under", args);
    }

    public Chart focusAbove(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("focus_above", args);
    }

    public Chart focusAbove(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("focus_above", args);
    }

    public Chart highlightAbove(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("highlight_above", args);
    }

    public Chart highlightAbove(double threshold, Double opacity) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "opacity", opacity);
        return dispatch("highlight_above", args);
    }

    public Chart dimOthers(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("dim_others", args);
    }

    public Chart dimOthers(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("dim_others", args);
    }

    public Chart dimRest(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("dim_rest", args);
    }

    public Chart dimRest(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("dim_rest", args);
    }

    public Chart downscale(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("downscale", args);
    }

    public Chart downscale(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("downscale", args);
    }

    public Chart fadeOthers(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("fade_others", args);
    }

    public Chart fadeOthers(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("fade_others", args);
    }

    public Chart focus(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("focus", args);
    }

    public Chart focus(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("focus", args);
    }

    public Chart highlightTop(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("highlight_top", args);
    }

    public Chart highlightTop(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("highlight_top", args);
    }

    public Chart isolate(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("isolate", args);
    }

    public Chart isolate(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("isolate", args);
    }

    public Chart keepOnly(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("keep_only", args);
    }

    public Chart keepOnly(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("keep_only", args);
    }

    public Chart showOnly(int[] keep) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        return dispatch("show_only", args);
    }

    public Chart showOnly(int[] keep, Double opacity) {
        Map<String, Object> args = args();
        put(args, "keep", keep);
        put(args, "opacity", opacity);
        return dispatch("show_only", args);
    }

    public Chart downsample() {
        Map<String, Object> args = args();
        return dispatch("downsample", args);
    }

    public Chart downsample(Integer n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("downsample", args);
    }

    public Chart downsample(Integer n, String method) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "method", method);
        return dispatch("downsample", args);
    }

    public Chart decimate() {
        Map<String, Object> args = args();
        return dispatch("decimate", args);
    }

    public Chart decimate(Integer n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("decimate", args);
    }

    public Chart decimate(Integer n, String method) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "method", method);
        return dispatch("decimate", args);
    }

    public Chart lod() {
        Map<String, Object> args = args();
        return dispatch("lod", args);
    }

    public Chart lod(Integer n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("lod", args);
    }

    public Chart lod(Integer n, String method) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "method", method);
        return dispatch("lod", args);
    }

    public Chart drawTool() {
        Map<String, Object> args = args();
        return dispatch("draw_tool", args);
    }

    public Chart drawTool(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("draw_tool", args);
    }

    public Chart annotateTool() {
        Map<String, Object> args = args();
        return dispatch("annotate_tool", args);
    }

    public Chart annotateTool(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("annotate_tool", args);
    }

    public Chart paintbrush() {
        Map<String, Object> args = args();
        return dispatch("paintbrush", args);
    }

    public Chart paintbrush(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("paintbrush", args);
    }

    public Chart pen() {
        Map<String, Object> args = args();
        return dispatch("pen", args);
    }

    public Chart pen(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("pen", args);
    }

    public Chart sketch() {
        Map<String, Object> args = args();
        return dispatch("sketch", args);
    }

    public Chart sketch(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("sketch", args);
    }

    public Chart whiteboard() {
        Map<String, Object> args = args();
        return dispatch("whiteboard", args);
    }

    public Chart whiteboard(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("whiteboard", args);
    }

    public Chart errorBars(double margin) {
        Map<String, Object> args = args();
        put(args, "margin", margin);
        return dispatch("error_bars", args);
    }

    public Chart errorBars(double margin, String color) {
        Map<String, Object> args = args();
        put(args, "margin", margin);
        put(args, "color", color);
        return dispatch("error_bars", args);
    }

    public Chart errorbar(double margin) {
        Map<String, Object> args = args();
        put(args, "margin", margin);
        return dispatch("errorbar", args);
    }

    public Chart errorbar(double margin, String color) {
        Map<String, Object> args = args();
        put(args, "margin", margin);
        put(args, "color", color);
        return dispatch("errorbar", args);
    }

    public Chart eventMarkers(int[] indices, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        return dispatch("event_markers", args);
    }

    public Chart eventMarkers(int[] indices, List<String> labels, String color) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        put(args, "color", color);
        return dispatch("event_markers", args);
    }

    public Chart annotateEvents(int[] indices, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        return dispatch("annotate_events", args);
    }

    public Chart annotateEvents(int[] indices, List<String> labels, String color) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        put(args, "color", color);
        return dispatch("annotate_events", args);
    }

    public Chart eventLines(int[] indices, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        return dispatch("event_lines", args);
    }

    public Chart eventLines(int[] indices, List<String> labels, String color) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        put(args, "color", color);
        return dispatch("event_lines", args);
    }

    public Chart markEvents(int[] indices, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        return dispatch("mark_events", args);
    }

    public Chart markEvents(int[] indices, List<String> labels, String color) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        put(args, "color", color);
        return dispatch("mark_events", args);
    }

    public Chart milestones(int[] indices, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        return dispatch("milestones", args);
    }

    public Chart milestones(int[] indices, List<String> labels, String color) {
        Map<String, Object> args = args();
        put(args, "indices", indices);
        put(args, "labels", labels);
        put(args, "color", color);
        return dispatch("milestones", args);
    }

    public Chart exportButton() {
        Map<String, Object> args = args();
        return dispatch("export_button", args);
    }

    public Chart downloadButton() {
        Map<String, Object> args = args();
        return dispatch("download_button", args);
    }

    public Chart exportBtn() {
        Map<String, Object> args = args();
        return dispatch("export_btn", args);
    }

    public Chart withExportButton() {
        Map<String, Object> args = args();
        return dispatch("with_export_button", args);
    }

    public Chart fillBetween() {
        Map<String, Object> args = args();
        return dispatch("fill_between", args);
    }

    public Chart fillBetween(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("fill_between", args);
    }

    public Chart fillBetween(String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("fill_between", args);
    }

    public Chart areaFill() {
        Map<String, Object> args = args();
        return dispatch("area_fill", args);
    }

    public Chart areaFill(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("area_fill", args);
    }

    public Chart areaFill(String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("area_fill", args);
    }

    public Chart fillArea() {
        Map<String, Object> args = args();
        return dispatch("fill_area", args);
    }

    public Chart fillArea(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("fill_area", args);
    }

    public Chart fillArea(String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("fill_area", args);
    }

    public Chart flip() {
        Map<String, Object> args = args();
        return dispatch("flip", args);
    }

    public Chart swapAxes() {
        Map<String, Object> args = args();
        return dispatch("swap_axes", args);
    }

    public Chart transpose() {
        Map<String, Object> args = args();
        return dispatch("transpose", args);
    }

    public Chart flourish() {
        Map<String, Object> args = args();
        return dispatch("flourish", args);
    }

    public Chart flourish(Double density) {
        Map<String, Object> args = args();
        put(args, "density", density);
        return dispatch("flourish", args);
    }

    public Chart flourish(Double density, Integer seed) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        return dispatch("flourish", args);
    }

    public Chart flourish(Double density, Integer seed, String color) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        put(args, "color", color);
        return dispatch("flourish", args);
    }

    public Chart dots() {
        Map<String, Object> args = args();
        return dispatch("dots", args);
    }

    public Chart dots(Double density) {
        Map<String, Object> args = args();
        put(args, "density", density);
        return dispatch("dots", args);
    }

    public Chart dots(Double density, Integer seed) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        return dispatch("dots", args);
    }

    public Chart dots(Double density, Integer seed, String color) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        put(args, "color", color);
        return dispatch("dots", args);
    }

    public Chart grain() {
        Map<String, Object> args = args();
        return dispatch("grain", args);
    }

    public Chart grain(Double density) {
        Map<String, Object> args = args();
        put(args, "density", density);
        return dispatch("grain", args);
    }

    public Chart grain(Double density, Integer seed) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        return dispatch("grain", args);
    }

    public Chart grain(Double density, Integer seed, String color) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        put(args, "color", color);
        return dispatch("grain", args);
    }

    public Chart particles() {
        Map<String, Object> args = args();
        return dispatch("particles", args);
    }

    public Chart particles(Double density) {
        Map<String, Object> args = args();
        put(args, "density", density);
        return dispatch("particles", args);
    }

    public Chart particles(Double density, Integer seed) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        return dispatch("particles", args);
    }

    public Chart particles(Double density, Integer seed, String color) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        put(args, "color", color);
        return dispatch("particles", args);
    }

    public Chart texture() {
        Map<String, Object> args = args();
        return dispatch("texture", args);
    }

    public Chart texture(Double density) {
        Map<String, Object> args = args();
        put(args, "density", density);
        return dispatch("texture", args);
    }

    public Chart texture(Double density, Integer seed) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        return dispatch("texture", args);
    }

    public Chart texture(Double density, Integer seed, String color) {
        Map<String, Object> args = args();
        put(args, "density", density);
        put(args, "seed", seed);
        put(args, "color", color);
        return dispatch("texture", args);
    }

    public Chart focusMode() {
        Map<String, Object> args = args();
        return dispatch("focus_mode", args);
    }

    public Chart hoverDimSlices() {
        Map<String, Object> args = args();
        return dispatch("hover_dim_slices", args);
    }

    public Chart layerFocus() {
        Map<String, Object> args = args();
        return dispatch("layer_focus", args);
    }

    public Chart plotlyFocus() {
        Map<String, Object> args = args();
        return dispatch("plotly_focus", args);
    }

    public Chart sliceFocus() {
        Map<String, Object> args = args();
        return dispatch("slice_focus", args);
    }

    public Chart sunburstFocus() {
        Map<String, Object> args = args();
        return dispatch("sunburst_focus", args);
    }

    public Chart font(String name) {
        Map<String, Object> args = args();
        put(args, "name", name);
        return dispatch("font", args);
    }

    public Chart fontFamily(String name) {
        Map<String, Object> args = args();
        put(args, "name", name);
        return dispatch("font_family", args);
    }

    public Chart setFont(String name) {
        Map<String, Object> args = args();
        put(args, "name", name);
        return dispatch("set_font", args);
    }

    public Chart forecastLine() {
        Map<String, Object> args = args();
        return dispatch("forecast_line", args);
    }

    public Chart forecastLine(Integer periods) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        return dispatch("forecast_line", args);
    }

    public Chart forecastLine(Integer periods, String color) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        put(args, "color", color);
        return dispatch("forecast_line", args);
    }

    public Chart extrapolate() {
        Map<String, Object> args = args();
        return dispatch("extrapolate", args);
    }

    public Chart extrapolate(Integer periods) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        return dispatch("extrapolate", args);
    }

    public Chart extrapolate(Integer periods, String color) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        put(args, "color", color);
        return dispatch("extrapolate", args);
    }

    public Chart forecast() {
        Map<String, Object> args = args();
        return dispatch("forecast", args);
    }

    public Chart forecast(Integer periods) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        return dispatch("forecast", args);
    }

    public Chart forecast(Integer periods, String color) {
        Map<String, Object> args = args();
        put(args, "periods", periods);
        put(args, "color", color);
        return dispatch("forecast", args);
    }

    public Chart frames(double[][] frames) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        return dispatch("frames", args);
    }

    public Chart frames(double[][] frames, Integer speedMs) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        return dispatch("frames", args);
    }

    public Chart frames(double[][] frames, Integer speedMs, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        put(args, "labels", labels);
        return dispatch("frames", args);
    }

    public Chart animateFrames(double[][] frames) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        return dispatch("animate_frames", args);
    }

    public Chart animateFrames(double[][] frames, Integer speedMs) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        return dispatch("animate_frames", args);
    }

    public Chart animateFrames(double[][] frames, Integer speedMs, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        put(args, "labels", labels);
        return dispatch("animate_frames", args);
    }

    public Chart frameAnimation(double[][] frames) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        return dispatch("frame_animation", args);
    }

    public Chart frameAnimation(double[][] frames, Integer speedMs) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        return dispatch("frame_animation", args);
    }

    public Chart frameAnimation(double[][] frames, Integer speedMs, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        put(args, "labels", labels);
        return dispatch("frame_animation", args);
    }

    public Chart play(double[][] frames) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        return dispatch("play", args);
    }

    public Chart play(double[][] frames, Integer speedMs) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        return dispatch("play", args);
    }

    public Chart play(double[][] frames, Integer speedMs, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        put(args, "labels", labels);
        return dispatch("play", args);
    }

    public Chart sliderAnimation(double[][] frames) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        return dispatch("slider_animation", args);
    }

    public Chart sliderAnimation(double[][] frames, Integer speedMs) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        return dispatch("slider_animation", args);
    }

    public Chart sliderAnimation(double[][] frames, Integer speedMs, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "frames", frames);
        put(args, "speed_ms", speedMs);
        put(args, "labels", labels);
        return dispatch("slider_animation", args);
    }

    public Chart glow() {
        Map<String, Object> args = args();
        return dispatch("glow", args);
    }

    public Chart glow(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("glow", args);
    }

    public Chart neon() {
        Map<String, Object> args = args();
        return dispatch("neon", args);
    }

    public Chart neon(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("neon", args);
    }

    public Chart gradient() {
        Map<String, Object> args = args();
        return dispatch("gradient", args);
    }

    public Chart gradient(String colorscale) {
        Map<String, Object> args = args();
        put(args, "colorscale", colorscale);
        return dispatch("gradient", args);
    }

    public Chart colorize() {
        Map<String, Object> args = args();
        return dispatch("colorize", args);
    }

    public Chart colorize(String colorscale) {
        Map<String, Object> args = args();
        put(args, "colorscale", colorscale);
        return dispatch("colorize", args);
    }

    public Chart recolorByValue() {
        Map<String, Object> args = args();
        return dispatch("recolor_by_value", args);
    }

    public Chart recolorByValue(String colorscale) {
        Map<String, Object> args = args();
        put(args, "colorscale", colorscale);
        return dispatch("recolor_by_value", args);
    }

    public Chart valueGradient() {
        Map<String, Object> args = args();
        return dispatch("value_gradient", args);
    }

    public Chart valueGradient(String colorscale) {
        Map<String, Object> args = args();
        put(args, "colorscale", colorscale);
        return dispatch("value_gradient", args);
    }

    public Chart gridAt(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("grid_at", args);
    }

    public Chart gridAt(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("grid_at", args);
    }

    public Chart gridAt(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("grid_at", args);
    }

    public Chart baseline(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("baseline", args);
    }

    public Chart baseline(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("baseline", args);
    }

    public Chart baseline(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("baseline", args);
    }

    public Chart refLine(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("ref_line", args);
    }

    public Chart refLine(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("ref_line", args);
    }

    public Chart refLine(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("ref_line", args);
    }

    public Chart thresholdLine(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("threshold_line", args);
    }

    public Chart thresholdLine(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("threshold_line", args);
    }

    public Chart thresholdLine(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("threshold_line", args);
    }

    public Chart valueLine(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("value_line", args);
    }

    public Chart valueLine(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("value_line", args);
    }

    public Chart valueLine(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("value_line", args);
    }

    public Chart gridX() {
        Map<String, Object> args = args();
        return dispatch("grid_x", args);
    }

    public Chart gridHorizontal() {
        Map<String, Object> args = args();
        return dispatch("grid_horizontal", args);
    }

    public Chart xGrid() {
        Map<String, Object> args = args();
        return dispatch("x_grid", args);
    }

    public Chart gridY() {
        Map<String, Object> args = args();
        return dispatch("grid_y", args);
    }

    public Chart gridVertical() {
        Map<String, Object> args = args();
        return dispatch("grid_vertical", args);
    }

    public Chart yGrid() {
        Map<String, Object> args = args();
        return dispatch("y_grid", args);
    }

    public Chart gridlines() {
        Map<String, Object> args = args();
        return dispatch("gridlines", args);
    }

    public Chart gridlines(Boolean on) {
        Map<String, Object> args = args();
        put(args, "on", on);
        return dispatch("gridlines", args);
    }

    public Chart group(String name) {
        Map<String, Object> args = args();
        put(args, "name", name);
        return dispatch("group", args);
    }

    public Chart group(String name, String position) {
        Map<String, Object> args = args();
        put(args, "name", name);
        put(args, "position", position);
        return dispatch("group", args);
    }

    public Chart tabGroup(String name) {
        Map<String, Object> args = args();
        put(args, "name", name);
        return dispatch("tab_group", args);
    }

    public Chart tabGroup(String name, String position) {
        Map<String, Object> args = args();
        put(args, "name", name);
        put(args, "position", position);
        return dispatch("tab_group", args);
    }

    public Chart groupHoverOpacity() {
        Map<String, Object> args = args();
        return dispatch("group_hover_opacity", args);
    }

    public Chart groupHoverOpacity(Double dim) {
        Map<String, Object> args = args();
        put(args, "dim", dim);
        return dispatch("group_hover_opacity", args);
    }

    public Chart groupHover() {
        Map<String, Object> args = args();
        return dispatch("group_hover", args);
    }

    public Chart groupHover(Double dim) {
        Map<String, Object> args = args();
        put(args, "dim", dim);
        return dispatch("group_hover", args);
    }

    public Chart hoverDim() {
        Map<String, Object> args = args();
        return dispatch("hover_dim", args);
    }

    public Chart hoverDim(Double dim) {
        Map<String, Object> args = args();
        put(args, "dim", dim);
        return dispatch("hover_dim", args);
    }

    public Chart growthBadge() {
        Map<String, Object> args = args();
        return dispatch("growth_badge", args);
    }

    public Chart growthBadge(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("growth_badge", args);
    }

    public Chart growth() {
        Map<String, Object> args = args();
        return dispatch("growth", args);
    }

    public Chart growth(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("growth", args);
    }

    public Chart heatify() {
        Map<String, Object> args = args();
        return dispatch("heatify", args);
    }

    public Chart heatify(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("heatify", args);
    }

    public Chart heatGauge() {
        Map<String, Object> args = args();
        return dispatch("heat_gauge", args);
    }

    public Chart heatGauge(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("heat_gauge", args);
    }

    public Chart valueHeatmap() {
        Map<String, Object> args = args();
        return dispatch("value_heatmap", args);
    }

    public Chart valueHeatmap(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("value_heatmap", args);
    }

    public Chart heightPx(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("height_px", args);
    }

    public Chart height(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("height", args);
    }

    public Chart hideGrid() {
        Map<String, Object> args = args();
        return dispatch("hide_grid", args);
    }

    public Chart noGrid() {
        Map<String, Object> args = args();
        return dispatch("no_grid", args);
    }

    public Chart highlight(int index) {
        Map<String, Object> args = args();
        put(args, "index", index);
        return dispatch("highlight", args);
    }

    public Chart highlight(int index, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "color", color);
        return dispatch("highlight", args);
    }

    public Chart mark(int index) {
        Map<String, Object> args = args();
        put(args, "index", index);
        return dispatch("mark", args);
    }

    public Chart mark(int index, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "color", color);
        return dispatch("mark", args);
    }

    public Chart spotlight(int index) {
        Map<String, Object> args = args();
        put(args, "index", index);
        return dispatch("spotlight", args);
    }

    public Chart spotlight(int index, String color) {
        Map<String, Object> args = args();
        put(args, "index", index);
        put(args, "color", color);
        return dispatch("spotlight", args);
    }

    public Chart highlightGroup(List<String> labels) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        return dispatch("highlight_group", args);
    }

    public Chart highlightGroup(List<String> labels, Double dim) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        put(args, "dim", dim);
        return dispatch("highlight_group", args);
    }

    public Chart focusGroup(List<String> labels) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        return dispatch("focus_group", args);
    }

    public Chart focusGroup(List<String> labels, Double dim) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        put(args, "dim", dim);
        return dispatch("focus_group", args);
    }

    public Chart highlightLabels(List<String> labels) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        return dispatch("highlight_labels", args);
    }

    public Chart highlightLabels(List<String> labels, Double dim) {
        Map<String, Object> args = args();
        put(args, "labels", labels);
        put(args, "dim", dim);
        return dispatch("highlight_labels", args);
    }

    public Chart highlightRange(int low, int high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("highlight_range", args);
    }

    public Chart highlightRange(int low, int high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("highlight_range", args);
    }

    public Chart highlightRange(int low, int high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("highlight_range", args);
    }

    public Chart hlRange(int low, int high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("hl_range", args);
    }

    public Chart hlRange(int low, int high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("hl_range", args);
    }

    public Chart hlRange(int low, int high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("hl_range", args);
    }

    public Chart idxBand(int low, int high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("idx_band", args);
    }

    public Chart idxBand(int low, int high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("idx_band", args);
    }

    public Chart idxBand(int low, int high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("idx_band", args);
    }

    public Chart hline(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("hline", args);
    }

    public Chart hline(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("hline", args);
    }

    public Chart hline(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("hline", args);
    }

    public Chart hrule(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("hrule", args);
    }

    public Chart hrule(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("hrule", args);
    }

    public Chart hrule(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("hrule", args);
    }

    public Chart targetLine(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("target_line", args);
    }

    public Chart targetLine(double value, String color) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        return dispatch("target_line", args);
    }

    public Chart targetLine(double value, String color, String label) {
        Map<String, Object> args = args();
        put(args, "value", value);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("target_line", args);
    }

    public Chart horizontal() {
        Map<String, Object> args = args();
        return dispatch("horizontal", args);
    }

    public Chart flipH() {
        Map<String, Object> args = args();
        return dispatch("flip_h", args);
    }

    public Chart hbar() {
        Map<String, Object> args = args();
        return dispatch("hbar", args);
    }

    public Chart hover() {
        Map<String, Object> args = args();
        return dispatch("hover", args);
    }

    public Chart hover(Boolean on) {
        Map<String, Object> args = args();
        put(args, "on", on);
        return dispatch("hover", args);
    }

    public Chart hoverFamily() {
        Map<String, Object> args = args();
        return dispatch("hover_family", args);
    }

    public Chart familyHover() {
        Map<String, Object> args = args();
        return dispatch("family_hover", args);
    }

    public Chart highlightFamily() {
        Map<String, Object> args = args();
        return dispatch("highlight_family", args);
    }

    public Chart highlightLineage() {
        Map<String, Object> args = args();
        return dispatch("highlight_lineage", args);
    }

    public Chart hoverGroup() {
        Map<String, Object> args = args();
        return dispatch("hover_group", args);
    }

    public Chart hoverLineage() {
        Map<String, Object> args = args();
        return dispatch("hover_lineage", args);
    }

    public Chart hoverSlots(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("hover_slots", args);
    }

    public Chart hoverData(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("hover_data", args);
    }

    public Chart hoverJson(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("hover_json", args);
    }

    public Chart setHover(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("set_hover", args);
    }

    public Chart tooltipSlots(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("tooltip_slots", args);
    }

    public Chart withHover(String slotsJson) {
        Map<String, Object> args = args();
        put(args, "slots_json", slotsJson);
        return dispatch("with_hover", args);
    }

    public Chart hstack(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("hstack", args);
    }

    public Chart hstack(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("hstack", args);
    }

    public Chart columns(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("columns", args);
    }

    public Chart columns(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("columns", args);
    }

    public Chart sideBySide(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("side_by_side", args);
    }

    public Chart sideBySide(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("side_by_side", args);
    }

    public Chart twoCol(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("two_col", args);
    }

    public Chart twoCol(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("two_col", args);
    }

    public Chart imageBg(String url) {
        Map<String, Object> args = args();
        put(args, "url", url);
        return dispatch("image_bg", args);
    }

    public Chart imageBg(String url, Double opacity) {
        Map<String, Object> args = args();
        put(args, "url", url);
        put(args, "opacity", opacity);
        return dispatch("image_bg", args);
    }

    public Chart backgroundImage(String url) {
        Map<String, Object> args = args();
        put(args, "url", url);
        return dispatch("background_image", args);
    }

    public Chart backgroundImage(String url, Double opacity) {
        Map<String, Object> args = args();
        put(args, "url", url);
        put(args, "opacity", opacity);
        return dispatch("background_image", args);
    }

    public Chart bgImage(String url) {
        Map<String, Object> args = args();
        put(args, "url", url);
        return dispatch("bg_image", args);
    }

    public Chart bgImage(String url, Double opacity) {
        Map<String, Object> args = args();
        put(args, "url", url);
        put(args, "opacity", opacity);
        return dispatch("bg_image", args);
    }

    public Chart injectCss(String css) {
        Map<String, Object> args = args();
        put(args, "css", css);
        return dispatch("inject_css", args);
    }

    public Chart css(String css) {
        Map<String, Object> args = args();
        put(args, "css", css);
        return dispatch("css", args);
    }

    public Chart customCss(String css) {
        Map<String, Object> args = args();
        put(args, "css", css);
        return dispatch("custom_css", args);
    }

    public Chart injectJs(String js) {
        Map<String, Object> args = args();
        put(args, "js", js);
        return dispatch("inject_js", args);
    }

    public Chart customJs(String js) {
        Map<String, Object> args = args();
        put(args, "js", js);
        return dispatch("custom_js", args);
    }

    public Chart js(String js) {
        Map<String, Object> args = args();
        put(args, "js", js);
        return dispatch("js", args);
    }

    public Chart iqrBand() {
        Map<String, Object> args = args();
        return dispatch("iqr_band", args);
    }

    public Chart iqrBand(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("iqr_band", args);
    }

    public Chart iqrBand(String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("iqr_band", args);
    }

    public Chart iqr() {
        Map<String, Object> args = args();
        return dispatch("iqr", args);
    }

    public Chart iqr(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("iqr", args);
    }

    public Chart iqr(String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("iqr", args);
    }

    public Chart labelPosition() {
        Map<String, Object> args = args();
        return dispatch("label_position", args);
    }

    public Chart labelPosition(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("label_position", args);
    }

    public Chart labelsAt() {
        Map<String, Object> args = args();
        return dispatch("labels_at", args);
    }

    public Chart labelsAt(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("labels_at", args);
    }

    public Chart lasso() {
        Map<String, Object> args = args();
        return dispatch("lasso", args);
    }

    public Chart boxSelect() {
        Map<String, Object> args = args();
        return dispatch("box_select", args);
    }

    public Chart rectSelect() {
        Map<String, Object> args = args();
        return dispatch("rect_select", args);
    }

    public Chart rubberBand() {
        Map<String, Object> args = args();
        return dispatch("rubber_band", args);
    }

    public Chart legend() {
        Map<String, Object> args = args();
        return dispatch("legend", args);
    }

    public Chart legend(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("legend", args);
    }

    public Chart showLeg() {
        Map<String, Object> args = args();
        return dispatch("show_leg", args);
    }

    public Chart showLeg(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("show_leg", args);
    }

    public Chart legendOffset() {
        Map<String, Object> args = args();
        return dispatch("legend_offset", args);
    }

    public Chart legendOffset(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("legend_offset", args);
    }

    public Chart legendOffset(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("legend_offset", args);
    }

    public Chart moveLegend() {
        Map<String, Object> args = args();
        return dispatch("move_legend", args);
    }

    public Chart moveLegend(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("move_legend", args);
    }

    public Chart moveLegend(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("move_legend", args);
    }

    public Chart shiftLegend() {
        Map<String, Object> args = args();
        return dispatch("shift_legend", args);
    }

    public Chart shiftLegend(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("shift_legend", args);
    }

    public Chart shiftLegend(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("shift_legend", args);
    }

    public Chart legendPosition() {
        Map<String, Object> args = args();
        return dispatch("legend_position", args);
    }

    public Chart legendPosition(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("legend_position", args);
    }

    public Chart legPos() {
        Map<String, Object> args = args();
        return dispatch("leg_pos", args);
    }

    public Chart legPos(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("leg_pos", args);
    }

    public Chart logScale() {
        Map<String, Object> args = args();
        return dispatch("log_scale", args);
    }

    public Chart logy() {
        Map<String, Object> args = args();
        return dispatch("logy", args);
    }

    public Chart maskCircle() {
        Map<String, Object> args = args();
        return dispatch("mask_circle", args);
    }

    public Chart maskCircle(Double cx) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        return dispatch("mask_circle", args);
    }

    public Chart maskCircle(Double cx, Double cy) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        return dispatch("mask_circle", args);
    }

    public Chart maskCircle(Double cx, Double cy, Double r) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        put(args, "r", r);
        return dispatch("mask_circle", args);
    }

    public Chart circleMask() {
        Map<String, Object> args = args();
        return dispatch("circle_mask", args);
    }

    public Chart circleMask(Double cx) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        return dispatch("circle_mask", args);
    }

    public Chart circleMask(Double cx, Double cy) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        return dispatch("circle_mask", args);
    }

    public Chart circleMask(Double cx, Double cy, Double r) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        put(args, "r", r);
        return dispatch("circle_mask", args);
    }

    public Chart clipCircle() {
        Map<String, Object> args = args();
        return dispatch("clip_circle", args);
    }

    public Chart clipCircle(Double cx) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        return dispatch("clip_circle", args);
    }

    public Chart clipCircle(Double cx, Double cy) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        return dispatch("clip_circle", args);
    }

    public Chart clipCircle(Double cx, Double cy, Double r) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        put(args, "r", r);
        return dispatch("clip_circle", args);
    }

    public Chart roundMask() {
        Map<String, Object> args = args();
        return dispatch("round_mask", args);
    }

    public Chart roundMask(Double cx) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        return dispatch("round_mask", args);
    }

    public Chart roundMask(Double cx, Double cy) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        return dispatch("round_mask", args);
    }

    public Chart roundMask(Double cx, Double cy, Double r) {
        Map<String, Object> args = args();
        put(args, "cx", cx);
        put(args, "cy", cy);
        put(args, "r", r);
        return dispatch("round_mask", args);
    }

    public Chart maskPoly() {
        Map<String, Object> args = args();
        return dispatch("mask_poly", args);
    }

    public Chart maskPoly(Integer sides) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        return dispatch("mask_poly", args);
    }

    public Chart maskPoly(Integer sides, Double rotation) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        put(args, "rotation", rotation);
        return dispatch("mask_poly", args);
    }

    public Chart hexMask() {
        Map<String, Object> args = args();
        return dispatch("hex_mask", args);
    }

    public Chart hexMask(Integer sides) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        return dispatch("hex_mask", args);
    }

    public Chart hexMask(Integer sides, Double rotation) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        put(args, "rotation", rotation);
        return dispatch("hex_mask", args);
    }

    public Chart polygonMask() {
        Map<String, Object> args = args();
        return dispatch("polygon_mask", args);
    }

    public Chart polygonMask(Integer sides) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        return dispatch("polygon_mask", args);
    }

    public Chart polygonMask(Integer sides, Double rotation) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        put(args, "rotation", rotation);
        return dispatch("polygon_mask", args);
    }

    public Chart shapeMask() {
        Map<String, Object> args = args();
        return dispatch("shape_mask", args);
    }

    public Chart shapeMask(Integer sides) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        return dispatch("shape_mask", args);
    }

    public Chart shapeMask(Integer sides, Double rotation) {
        Map<String, Object> args = args();
        put(args, "sides", sides);
        put(args, "rotation", rotation);
        return dispatch("shape_mask", args);
    }

    public Chart mean() {
        Map<String, Object> args = args();
        return dispatch("mean", args);
    }

    public Chart mean(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("mean", args);
    }

    public Chart avgLine() {
        Map<String, Object> args = args();
        return dispatch("avg_line", args);
    }

    public Chart avgLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("avg_line", args);
    }

    public Chart meanLine() {
        Map<String, Object> args = args();
        return dispatch("mean_line", args);
    }

    public Chart meanLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("mean_line", args);
    }

    public Chart median() {
        Map<String, Object> args = args();
        return dispatch("median", args);
    }

    public Chart median(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("median", args);
    }

    public Chart medLine() {
        Map<String, Object> args = args();
        return dispatch("med_line", args);
    }

    public Chart medLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("med_line", args);
    }

    public Chart medianLine() {
        Map<String, Object> args = args();
        return dispatch("median_line", args);
    }

    public Chart medianLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("median_line", args);
    }

    public Chart morphBg() {
        Map<String, Object> args = args();
        return dispatch("morph_bg", args);
    }

    public Chart morphBg(String fromColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        return dispatch("morph_bg", args);
    }

    public Chart morphBg(String fromColor, String toColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        return dispatch("morph_bg", args);
    }

    public Chart morphBg(String fromColor, String toColor, Double duration) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        put(args, "duration", duration);
        return dispatch("morph_bg", args);
    }

    public Chart animatedBg() {
        Map<String, Object> args = args();
        return dispatch("animated_bg", args);
    }

    public Chart animatedBg(String fromColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        return dispatch("animated_bg", args);
    }

    public Chart animatedBg(String fromColor, String toColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        return dispatch("animated_bg", args);
    }

    public Chart animatedBg(String fromColor, String toColor, Double duration) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        put(args, "duration", duration);
        return dispatch("animated_bg", args);
    }

    public Chart gradientBg() {
        Map<String, Object> args = args();
        return dispatch("gradient_bg", args);
    }

    public Chart gradientBg(String fromColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        return dispatch("gradient_bg", args);
    }

    public Chart gradientBg(String fromColor, String toColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        return dispatch("gradient_bg", args);
    }

    public Chart gradientBg(String fromColor, String toColor, Double duration) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        put(args, "duration", duration);
        return dispatch("gradient_bg", args);
    }

    public Chart morphGradient() {
        Map<String, Object> args = args();
        return dispatch("morph_gradient", args);
    }

    public Chart morphGradient(String fromColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        return dispatch("morph_gradient", args);
    }

    public Chart morphGradient(String fromColor, String toColor) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        return dispatch("morph_gradient", args);
    }

    public Chart morphGradient(String fromColor, String toColor, Double duration) {
        Map<String, Object> args = args();
        put(args, "from_color", fromColor);
        put(args, "to_color", toColor);
        put(args, "duration", duration);
        return dispatch("morph_gradient", args);
    }

    public Chart movingAverage() {
        Map<String, Object> args = args();
        return dispatch("moving_average", args);
    }

    public Chart movingAverage(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("moving_average", args);
    }

    public Chart movingAverage(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("moving_average", args);
    }

    public Chart rollingMean() {
        Map<String, Object> args = args();
        return dispatch("rolling_mean", args);
    }

    public Chart rollingMean(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("rolling_mean", args);
    }

    public Chart rollingMean(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("rolling_mean", args);
    }

    public Chart neonBloom() {
        Map<String, Object> args = args();
        return dispatch("neon_bloom", args);
    }

    public Chart neonBloom(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("neon_bloom", args);
    }

    public Chart bloom() {
        Map<String, Object> args = args();
        return dispatch("bloom", args);
    }

    public Chart bloom(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("bloom", args);
    }

    public Chart neonGlow() {
        Map<String, Object> args = args();
        return dispatch("neon_glow", args);
    }

    public Chart neonGlow(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("neon_glow", args);
    }

    public Chart plasma() {
        Map<String, Object> args = args();
        return dispatch("plasma", args);
    }

    public Chart plasma(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("plasma", args);
    }

    public Chart niceXAxis() {
        Map<String, Object> args = args();
        return dispatch("nice_x_axis", args);
    }

    public Chart niceXAxis(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("nice_x_axis", args);
    }

    public Chart formatXAxis() {
        Map<String, Object> args = args();
        return dispatch("format_x_axis", args);
    }

    public Chart formatXAxis(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("format_x_axis", args);
    }

    public Chart roundXTicks() {
        Map<String, Object> args = args();
        return dispatch("round_x_ticks", args);
    }

    public Chart roundXTicks(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("round_x_ticks", args);
    }

    public Chart xTicksNice() {
        Map<String, Object> args = args();
        return dispatch("x_ticks_nice", args);
    }

    public Chart xTicksNice(Double step) {
        Map<String, Object> args = args();
        put(args, "step", step);
        return dispatch("x_ticks_nice", args);
    }

    public Chart noAxes() {
        Map<String, Object> args = args();
        return dispatch("no_axes", args);
    }

    public Chart dropAxes() {
        Map<String, Object> args = args();
        return dispatch("drop_axes", args);
    }

    public Chart hideAxes() {
        Map<String, Object> args = args();
        return dispatch("hide_axes", args);
    }

    public Chart hideAxis() {
        Map<String, Object> args = args();
        return dispatch("hide_axis", args);
    }

    public Chart noAxis() {
        Map<String, Object> args = args();
        return dispatch("no_axis", args);
    }

    public Chart removeAxes() {
        Map<String, Object> args = args();
        return dispatch("remove_axes", args);
    }

    public Chart noBackground() {
        Map<String, Object> args = args();
        return dispatch("no_background", args);
    }

    public Chart noBg() {
        Map<String, Object> args = args();
        return dispatch("no_bg", args);
    }

    public Chart transparentBg() {
        Map<String, Object> args = args();
        return dispatch("transparent_bg", args);
    }

    public Chart noHover() {
        Map<String, Object> args = args();
        return dispatch("no_hover", args);
    }

    public Chart noTooltip() {
        Map<String, Object> args = args();
        return dispatch("no_tooltip", args);
    }

    public Chart noLegend() {
        Map<String, Object> args = args();
        return dispatch("no_legend", args);
    }

    public Chart hideLegend() {
        Map<String, Object> args = args();
        return dispatch("hide_legend", args);
    }

    public Chart noRingGap() {
        Map<String, Object> args = args();
        return dispatch("no_ring_gap", args);
    }

    public Chart disableRingGap() {
        Map<String, Object> args = args();
        return dispatch("disable_ring_gap", args);
    }

    public Chart hideRingGap() {
        Map<String, Object> args = args();
        return dispatch("hide_ring_gap", args);
    }

    public Chart noRingGapControl() {
        Map<String, Object> args = args();
        return dispatch("no_ring_gap_control", args);
    }

    public Chart noSelect() {
        Map<String, Object> args = args();
        return dispatch("no_select", args);
    }

    public Chart disableSelect() {
        Map<String, Object> args = args();
        return dispatch("disable_select", args);
    }

    public Chart noTextSelect() {
        Map<String, Object> args = args();
        return dispatch("no_text_select", args);
    }

    public Chart preventSelect() {
        Map<String, Object> args = args();
        return dispatch("prevent_select", args);
    }

    public Chart unselectable() {
        Map<String, Object> args = args();
        return dispatch("unselectable", args);
    }

    public Chart noTitle() {
        Map<String, Object> args = args();
        return dispatch("no_title", args);
    }

    public Chart hideTitle() {
        Map<String, Object> args = args();
        return dispatch("hide_title", args);
    }

    public Chart noValue() {
        Map<String, Object> args = args();
        return dispatch("no_value", args);
    }

    public Chart hideValue() {
        Map<String, Object> args = args();
        return dispatch("hide_value", args);
    }

    public Chart hideValues() {
        Map<String, Object> args = args();
        return dispatch("hide_values", args);
    }

    public Chart noDataLabels() {
        Map<String, Object> args = args();
        return dispatch("no_data_labels", args);
    }

    public Chart noValues() {
        Map<String, Object> args = args();
        return dispatch("no_values", args);
    }

    public Chart noXAxis() {
        Map<String, Object> args = args();
        return dispatch("no_x_axis", args);
    }

    public Chart dropX() {
        Map<String, Object> args = args();
        return dispatch("drop_x", args);
    }

    public Chart hideX() {
        Map<String, Object> args = args();
        return dispatch("hide_x", args);
    }

    public Chart hideXAxis() {
        Map<String, Object> args = args();
        return dispatch("hide_x_axis", args);
    }

    public Chart noX() {
        Map<String, Object> args = args();
        return dispatch("no_x", args);
    }

    public Chart removeX() {
        Map<String, Object> args = args();
        return dispatch("remove_x", args);
    }

    public Chart noYAxis() {
        Map<String, Object> args = args();
        return dispatch("no_y_axis", args);
    }

    public Chart dropY() {
        Map<String, Object> args = args();
        return dispatch("drop_y", args);
    }

    public Chart hideY() {
        Map<String, Object> args = args();
        return dispatch("hide_y", args);
    }

    public Chart hideYAxis() {
        Map<String, Object> args = args();
        return dispatch("hide_y_axis", args);
    }

    public Chart noY() {
        Map<String, Object> args = args();
        return dispatch("no_y", args);
    }

    public Chart removeY() {
        Map<String, Object> args = args();
        return dispatch("remove_y", args);
    }

    public Chart orient3d() {
        Map<String, Object> args = args();
        return dispatch("orient3d", args);
    }

    public Chart orient3d(String mode) {
        Map<String, Object> args = args();
        put(args, "mode", mode);
        return dispatch("orient3d", args);
    }

    public Chart orientation3d() {
        Map<String, Object> args = args();
        return dispatch("orientation3d", args);
    }

    public Chart orientation3d(String mode) {
        Map<String, Object> args = args();
        put(args, "mode", mode);
        return dispatch("orientation3d", args);
    }

    public Chart rotate3d() {
        Map<String, Object> args = args();
        return dispatch("rotate3d", args);
    }

    public Chart rotate3d(String mode) {
        Map<String, Object> args = args();
        put(args, "mode", mode);
        return dispatch("rotate3d", args);
    }

    public Chart tilt3d() {
        Map<String, Object> args = args();
        return dispatch("tilt3d", args);
    }

    public Chart tilt3d(String mode) {
        Map<String, Object> args = args();
        put(args, "mode", mode);
        return dispatch("tilt3d", args);
    }

    public Chart outliers() {
        Map<String, Object> args = args();
        return dispatch("outliers", args);
    }

    public Chart outliers(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("outliers", args);
    }

    public Chart outliers(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("outliers", args);
    }

    public Chart anomalies() {
        Map<String, Object> args = args();
        return dispatch("anomalies", args);
    }

    public Chart anomalies(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("anomalies", args);
    }

    public Chart anomalies(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("anomalies", args);
    }

    public Chart flagOutliers() {
        Map<String, Object> args = args();
        return dispatch("flag_outliers", args);
    }

    public Chart flagOutliers(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("flag_outliers", args);
    }

    public Chart flagOutliers(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("flag_outliers", args);
    }

    public Chart scatterOutliers() {
        Map<String, Object> args = args();
        return dispatch("scatter_outliers", args);
    }

    public Chart scatterOutliers(Double thresholdStd) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        return dispatch("scatter_outliers", args);
    }

    public Chart scatterOutliers(Double thresholdStd, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_std", thresholdStd);
        put(args, "color", color);
        return dispatch("scatter_outliers", args);
    }

    public Chart outline() {
        Map<String, Object> args = args();
        return dispatch("outline", args);
    }

    public Chart outline(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("outline", args);
    }

    public Chart outline(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("outline", args);
    }

    public Chart border() {
        Map<String, Object> args = args();
        return dispatch("border", args);
    }

    public Chart border(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("border", args);
    }

    public Chart border(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("border", args);
    }

    public Chart stroke() {
        Map<String, Object> args = args();
        return dispatch("stroke", args);
    }

    public Chart stroke(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("stroke", args);
    }

    public Chart stroke(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("stroke", args);
    }

    public Chart palette(int[] colors) {
        Map<String, Object> args = args();
        put(args, "colors", colors);
        return dispatch("palette", args);
    }

    public Chart paretoMarker() {
        Map<String, Object> args = args();
        return dispatch("pareto_marker", args);
    }

    public Chart paretoMarker(Double thresholdPct) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        return dispatch("pareto_marker", args);
    }

    public Chart paretoMarker(Double thresholdPct, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        put(args, "color", color);
        return dispatch("pareto_marker", args);
    }

    public Chart eightyTwenty() {
        Map<String, Object> args = args();
        return dispatch("eighty_twenty", args);
    }

    public Chart eightyTwenty(Double thresholdPct) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        return dispatch("eighty_twenty", args);
    }

    public Chart eightyTwenty(Double thresholdPct, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        put(args, "color", color);
        return dispatch("eighty_twenty", args);
    }

    public Chart pareto() {
        Map<String, Object> args = args();
        return dispatch("pareto", args);
    }

    public Chart pareto(Double thresholdPct) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        return dispatch("pareto", args);
    }

    public Chart pareto(Double thresholdPct, String color) {
        Map<String, Object> args = args();
        put(args, "threshold_pct", thresholdPct);
        put(args, "color", color);
        return dispatch("pareto", args);
    }

    public Chart patternOverlay() {
        Map<String, Object> args = args();
        return dispatch("pattern_overlay", args);
    }

    public Chart patternOverlay(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("pattern_overlay", args);
    }

    public Chart patternOverlay(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("pattern_overlay", args);
    }

    public Chart fillPattern() {
        Map<String, Object> args = args();
        return dispatch("fill_pattern", args);
    }

    public Chart fillPattern(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("fill_pattern", args);
    }

    public Chart fillPattern(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("fill_pattern", args);
    }

    public Chart hatch() {
        Map<String, Object> args = args();
        return dispatch("hatch", args);
    }

    public Chart hatch(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("hatch", args);
    }

    public Chart hatch(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("hatch", args);
    }

    public Chart hatching() {
        Map<String, Object> args = args();
        return dispatch("hatching", args);
    }

    public Chart hatching(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("hatching", args);
    }

    public Chart hatching(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("hatching", args);
    }

    public Chart patternFill() {
        Map<String, Object> args = args();
        return dispatch("pattern_fill", args);
    }

    public Chart patternFill(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("pattern_fill", args);
    }

    public Chart patternFill(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("pattern_fill", args);
    }

    public Chart shapeTexture() {
        Map<String, Object> args = args();
        return dispatch("shape_texture", args);
    }

    public Chart shapeTexture(String pattern) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        return dispatch("shape_texture", args);
    }

    public Chart shapeTexture(String pattern, Double opacity) {
        Map<String, Object> args = args();
        put(args, "pattern", pattern);
        put(args, "opacity", opacity);
        return dispatch("shape_texture", args);
    }

    public Chart pctOfTotal() {
        Map<String, Object> args = args();
        return dispatch("pct_of_total", args);
    }

    public Chart pctOfTotal(Integer decimals) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        return dispatch("pct_of_total", args);
    }

    public Chart pctOfTotal(Integer decimals, String color) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        put(args, "color", color);
        return dispatch("pct_of_total", args);
    }

    public Chart pct() {
        Map<String, Object> args = args();
        return dispatch("pct", args);
    }

    public Chart pct(Integer decimals) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        return dispatch("pct", args);
    }

    public Chart pct(Integer decimals, String color) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        put(args, "color", color);
        return dispatch("pct", args);
    }

    public Chart percentileBand(double lowPct, double highPct) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        return dispatch("percentile_band", args);
    }

    public Chart percentileBand(double lowPct, double highPct, String color) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        put(args, "color", color);
        return dispatch("percentile_band", args);
    }

    public Chart percentileBand(double lowPct, double highPct, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("percentile_band", args);
    }

    public Chart pctBand(double lowPct, double highPct) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        return dispatch("pct_band", args);
    }

    public Chart pctBand(double lowPct, double highPct, String color) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        put(args, "color", color);
        return dispatch("pct_band", args);
    }

    public Chart pctBand(double lowPct, double highPct, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low_pct", lowPct);
        put(args, "high_pct", highPct);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("pct_band", args);
    }

    public Chart pick() {
        Map<String, Object> args = args();
        return dispatch("pick", args);
    }

    public Chart elementCompare() {
        Map<String, Object> args = args();
        return dispatch("element_compare", args);
    }

    public Chart selectCompare() {
        Map<String, Object> args = args();
        return dispatch("select_compare", args);
    }

    public Chart pngButton() {
        Map<String, Object> args = args();
        return dispatch("png_button", args);
    }

    public Chart downloadPng() {
        Map<String, Object> args = args();
        return dispatch("download_png", args);
    }

    public Chart exportPngButton() {
        Map<String, Object> args = args();
        return dispatch("export_png_button", args);
    }

    public Chart pngDownload() {
        Map<String, Object> args = args();
        return dispatch("png_download", args);
    }

    public Chart pulse() {
        Map<String, Object> args = args();
        return dispatch("pulse", args);
    }

    public Chart pulse(Double duration) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        return dispatch("pulse", args);
    }

    public Chart pulse(Double duration, int[] index) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        return dispatch("pulse", args);
    }

    public Chart pulse(Double duration, int[] index, Double above) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        return dispatch("pulse", args);
    }

    public Chart pulse(Double duration, int[] index, Double above, String color) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        put(args, "color", color);
        return dispatch("pulse", args);
    }

    public Chart beacon() {
        Map<String, Object> args = args();
        return dispatch("beacon", args);
    }

    public Chart beacon(Double duration) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        return dispatch("beacon", args);
    }

    public Chart beacon(Double duration, int[] index) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        return dispatch("beacon", args);
    }

    public Chart beacon(Double duration, int[] index, Double above) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        return dispatch("beacon", args);
    }

    public Chart beacon(Double duration, int[] index, Double above, String color) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        put(args, "color", color);
        return dispatch("beacon", args);
    }

    public Chart blink() {
        Map<String, Object> args = args();
        return dispatch("blink", args);
    }

    public Chart blink(Double duration) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        return dispatch("blink", args);
    }

    public Chart blink(Double duration, int[] index) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        return dispatch("blink", args);
    }

    public Chart blink(Double duration, int[] index, Double above) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        return dispatch("blink", args);
    }

    public Chart blink(Double duration, int[] index, Double above, String color) {
        Map<String, Object> args = args();
        put(args, "duration", duration);
        put(args, "index", index);
        put(args, "above", above);
        put(args, "color", color);
        return dispatch("blink", args);
    }

    public Chart rangeButtons() {
        Map<String, Object> args = args();
        return dispatch("range_buttons", args);
    }

    public Chart dateButtons() {
        Map<String, Object> args = args();
        return dispatch("date_buttons", args);
    }

    public Chart quickRange() {
        Map<String, Object> args = args();
        return dispatch("quick_range", args);
    }

    public Chart rangeSelector() {
        Map<String, Object> args = args();
        return dispatch("range_selector", args);
    }

    public Chart timeRangeButtons() {
        Map<String, Object> args = args();
        return dispatch("time_range_buttons", args);
    }

    public Chart rangeSlider() {
        Map<String, Object> args = args();
        return dispatch("range_slider", args);
    }

    public Chart dateRange() {
        Map<String, Object> args = args();
        return dispatch("date_range", args);
    }

    public Chart filterRange() {
        Map<String, Object> args = args();
        return dispatch("filter_range", args);
    }

    public Chart slider() {
        Map<String, Object> args = args();
        return dispatch("slider", args);
    }

    public Chart timeSlider() {
        Map<String, Object> args = args();
        return dispatch("time_slider", args);
    }

    public Chart rankBadges() {
        Map<String, Object> args = args();
        return dispatch("rank_badges", args);
    }

    public Chart rankBadges(Integer topN) {
        Map<String, Object> args = args();
        put(args, "top_n", topN);
        return dispatch("rank_badges", args);
    }

    public Chart rankBadges(Integer topN, String color) {
        Map<String, Object> args = args();
        put(args, "top_n", topN);
        put(args, "color", color);
        return dispatch("rank_badges", args);
    }

    public Chart ranks() {
        Map<String, Object> args = args();
        return dispatch("ranks", args);
    }

    public Chart ranks(Integer topN) {
        Map<String, Object> args = args();
        put(args, "top_n", topN);
        return dispatch("ranks", args);
    }

    public Chart ranks(Integer topN, String color) {
        Map<String, Object> args = args();
        put(args, "top_n", topN);
        put(args, "color", color);
        return dispatch("ranks", args);
    }

    public Chart rankLabels() {
        Map<String, Object> args = args();
        return dispatch("rank_labels", args);
    }

    public Chart rankLabels(Boolean ascending) {
        Map<String, Object> args = args();
        put(args, "ascending", ascending);
        return dispatch("rank_labels", args);
    }

    public Chart fullRanks() {
        Map<String, Object> args = args();
        return dispatch("full_ranks", args);
    }

    public Chart fullRanks(Boolean ascending) {
        Map<String, Object> args = args();
        put(args, "ascending", ascending);
        return dispatch("full_ranks", args);
    }

    public Chart rankAll() {
        Map<String, Object> args = args();
        return dispatch("rank_all", args);
    }

    public Chart rankAll(Boolean ascending) {
        Map<String, Object> args = args();
        put(args, "ascending", ascending);
        return dispatch("rank_all", args);
    }

    public Chart referenceBand(double low, double high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("reference_band", args);
    }

    public Chart referenceBand(double low, double high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("reference_band", args);
    }

    public Chart referenceBand(double low, double high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("reference_band", args);
    }

    public Chart refBand(double low, double high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("ref_band", args);
    }

    public Chart refBand(double low, double high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("ref_band", args);
    }

    public Chart refBand(double low, double high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("ref_band", args);
    }

    public Chart targetZone(double low, double high) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        return dispatch("target_zone", args);
    }

    public Chart targetZone(double low, double high, String color) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        return dispatch("target_zone", args);
    }

    public Chart targetZone(double low, double high, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "low", low);
        put(args, "high", high);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("target_zone", args);
    }

    public Chart responsive() {
        Map<String, Object> args = args();
        return dispatch("responsive", args);
    }

    public Chart autoSize() {
        Map<String, Object> args = args();
        return dispatch("auto_size", args);
    }

    public Chart fluid() {
        Map<String, Object> args = args();
        return dispatch("fluid", args);
    }

    public Chart rollingMedian() {
        Map<String, Object> args = args();
        return dispatch("rolling_median", args);
    }

    public Chart rollingMedian(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("rolling_median", args);
    }

    public Chart rollingMedian(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("rolling_median", args);
    }

    public Chart medianTrend() {
        Map<String, Object> args = args();
        return dispatch("median_trend", args);
    }

    public Chart medianTrend(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("median_trend", args);
    }

    public Chart medianTrend(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("median_trend", args);
    }

    public Chart robustAverage() {
        Map<String, Object> args = args();
        return dispatch("robust_average", args);
    }

    public Chart robustAverage(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("robust_average", args);
    }

    public Chart robustAverage(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("robust_average", args);
    }

    public Chart rollingStdBand() {
        Map<String, Object> args = args();
        return dispatch("rolling_std_band", args);
    }

    public Chart rollingStdBand(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("rolling_std_band", args);
    }

    public Chart rollingStdBand(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("rolling_std_band", args);
    }

    public Chart rollingStdBand(Integer window, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("rolling_std_band", args);
    }

    public Chart bollingerBand() {
        Map<String, Object> args = args();
        return dispatch("bollinger_band", args);
    }

    public Chart bollingerBand(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("bollinger_band", args);
    }

    public Chart bollingerBand(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("bollinger_band", args);
    }

    public Chart bollingerBand(Integer window, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("bollinger_band", args);
    }

    public Chart volatilityBand() {
        Map<String, Object> args = args();
        return dispatch("volatility_band", args);
    }

    public Chart volatilityBand(Integer window) {
        Map<String, Object> args = args();
        put(args, "window", window);
        return dispatch("volatility_band", args);
    }

    public Chart volatilityBand(Integer window, String color) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        return dispatch("volatility_band", args);
    }

    public Chart volatilityBand(Integer window, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "window", window);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("volatility_band", args);
    }

    public Chart rotate() {
        Map<String, Object> args = args();
        return dispatch("rotate", args);
    }

    public Chart rotate(Integer deg) {
        Map<String, Object> args = args();
        put(args, "deg", deg);
        return dispatch("rotate", args);
    }

    public Chart spin() {
        Map<String, Object> args = args();
        return dispatch("spin", args);
    }

    public Chart spin(Integer deg) {
        Map<String, Object> args = args();
        put(args, "deg", deg);
        return dispatch("spin", args);
    }

    public Chart rotateLabels(int angle) {
        Map<String, Object> args = args();
        put(args, "angle", angle);
        return dispatch("rotate_labels", args);
    }

    public Chart tiltLabels(int angle) {
        Map<String, Object> args = args();
        put(args, "angle", angle);
        return dispatch("tilt_labels", args);
    }

    public Chart scale(double factor) {
        Map<String, Object> args = args();
        put(args, "factor", factor);
        return dispatch("scale", args);
    }

    public Chart resize(double factor) {
        Map<String, Object> args = args();
        put(args, "factor", factor);
        return dispatch("resize", args);
    }

    public Chart scatterRegression() {
        Map<String, Object> args = args();
        return dispatch("scatter_regression", args);
    }

    public Chart scatterRegression(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("scatter_regression", args);
    }

    public Chart scatterRegression(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("scatter_regression", args);
    }

    public Chart lmplot() {
        Map<String, Object> args = args();
        return dispatch("lmplot", args);
    }

    public Chart lmplot(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("lmplot", args);
    }

    public Chart lmplot(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("lmplot", args);
    }

    public Chart regressionLine() {
        Map<String, Object> args = args();
        return dispatch("regression_line", args);
    }

    public Chart regressionLine(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("regression_line", args);
    }

    public Chart regressionLine(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("regression_line", args);
    }

    public Chart secondaryY(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("secondary_y", args);
    }

    public Chart secondaryY(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("secondary_y", args);
    }

    public Chart secondaryY(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("secondary_y", args);
    }

    public Chart dualAxis(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("dual_axis", args);
    }

    public Chart dualAxis(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("dual_axis", args);
    }

    public Chart dualAxis(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("dual_axis", args);
    }

    public Chart rightAxis(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("right_axis", args);
    }

    public Chart rightAxis(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("right_axis", args);
    }

    public Chart rightAxis(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("right_axis", args);
    }

    public Chart secondAxis(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("second_axis", args);
    }

    public Chart secondAxis(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("second_axis", args);
    }

    public Chart secondAxis(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("second_axis", args);
    }

    public Chart twinAxis(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("twin_axis", args);
    }

    public Chart twinAxis(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("twin_axis", args);
    }

    public Chart twinAxis(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("twin_axis", args);
    }

    public Chart y2(double[] values) {
        Map<String, Object> args = args();
        put(args, "values", values);
        return dispatch("y2", args);
    }

    public Chart y2(double[] values, String color) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        return dispatch("y2", args);
    }

    public Chart y2(double[] values, String color, String label) {
        Map<String, Object> args = args();
        put(args, "values", values);
        put(args, "color", color);
        put(args, "label", label);
        return dispatch("y2", args);
    }

    public Chart segmentBars() {
        Map<String, Object> args = args();
        return dispatch("segment_bars", args);
    }

    public Chart setBg() {
        Map<String, Object> args = args();
        return dispatch("set_bg", args);
    }

    public Chart setBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("set_bg", args);
    }

    public Chart background() {
        Map<String, Object> args = args();
        return dispatch("background", args);
    }

    public Chart background(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("background", args);
    }

    public Chart bg() {
        Map<String, Object> args = args();
        return dispatch("bg", args);
    }

    public Chart bg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("bg", args);
    }

    public Chart setFontSize(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("set_font_size", args);
    }

    public Chart fontSize(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("font_size", args);
    }

    public Chart setFrame() {
        Map<String, Object> args = args();
        return dispatch("set_frame", args);
    }

    public Chart setFrame(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("set_frame", args);
    }

    public Chart frame() {
        Map<String, Object> args = args();
        return dispatch("frame", args);
    }

    public Chart frame(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("frame", args);
    }

    public Chart setMargin(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("set_margin", args);
    }

    public Chart margin(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("margin", args);
    }

    public Chart setOpacity(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("set_opacity", args);
    }

    public Chart alpha(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("alpha", args);
    }

    public Chart opacity(double value) {
        Map<String, Object> args = args();
        put(args, "value", value);
        return dispatch("opacity", args);
    }

    public Chart setPadding(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("set_padding", args);
    }

    public Chart padding(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("padding", args);
    }

    public Chart shadow() {
        Map<String, Object> args = args();
        return dispatch("shadow", args);
    }

    public Chart shadow(Integer blur) {
        Map<String, Object> args = args();
        put(args, "blur", blur);
        return dispatch("shadow", args);
    }

    public Chart shadow(Integer blur, String color) {
        Map<String, Object> args = args();
        put(args, "blur", blur);
        put(args, "color", color);
        return dispatch("shadow", args);
    }

    public Chart dropShadow() {
        Map<String, Object> args = args();
        return dispatch("drop_shadow", args);
    }

    public Chart dropShadow(Integer blur) {
        Map<String, Object> args = args();
        put(args, "blur", blur);
        return dispatch("drop_shadow", args);
    }

    public Chart dropShadow(Integer blur, String color) {
        Map<String, Object> args = args();
        put(args, "blur", blur);
        put(args, "color", color);
        return dispatch("drop_shadow", args);
    }

    public Chart showGrid() {
        Map<String, Object> args = args();
        return dispatch("show_grid", args);
    }

    public Chart grid() {
        Map<String, Object> args = args();
        return dispatch("grid", args);
    }

    public Chart showLabels() {
        Map<String, Object> args = args();
        return dispatch("show_labels", args);
    }

    public Chart showLabels(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("show_labels", args);
    }

    public Chart showLabels(String position, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        return dispatch("show_labels", args);
    }

    public Chart showLabels(String position, List<String> labels, List<String> colors) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        put(args, "colors", colors);
        return dispatch("show_labels", args);
    }

    public Chart labels() {
        Map<String, Object> args = args();
        return dispatch("labels", args);
    }

    public Chart labels(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("labels", args);
    }

    public Chart labels(String position, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        return dispatch("labels", args);
    }

    public Chart labels(String position, List<String> labels, List<String> colors) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        put(args, "colors", colors);
        return dispatch("labels", args);
    }

    public Chart legendLabels() {
        Map<String, Object> args = args();
        return dispatch("legend_labels", args);
    }

    public Chart legendLabels(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("legend_labels", args);
    }

    public Chart legendLabels(String position, List<String> labels) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        return dispatch("legend_labels", args);
    }

    public Chart legendLabels(String position, List<String> labels, List<String> colors) {
        Map<String, Object> args = args();
        put(args, "position", position);
        put(args, "labels", labels);
        put(args, "colors", colors);
        return dispatch("legend_labels", args);
    }

    public Chart showLegend() {
        Map<String, Object> args = args();
        return dispatch("show_legend", args);
    }

    public Chart leg() {
        Map<String, Object> args = args();
        return dispatch("leg", args);
    }

    public Chart showTitle() {
        Map<String, Object> args = args();
        return dispatch("show_title", args);
    }

    public Chart titleOn() {
        Map<String, Object> args = args();
        return dispatch("title_on", args);
    }

    public Chart sigmaBands() {
        Map<String, Object> args = args();
        return dispatch("sigma_bands", args);
    }

    public Chart sigmaBands(Double n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("sigma_bands", args);
    }

    public Chart sigmaBands(Double n, String color) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        return dispatch("sigma_bands", args);
    }

    public Chart sigmaBands(Double n, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("sigma_bands", args);
    }

    public Chart controlBand() {
        Map<String, Object> args = args();
        return dispatch("control_band", args);
    }

    public Chart controlBand(Double n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("control_band", args);
    }

    public Chart controlBand(Double n, String color) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        return dispatch("control_band", args);
    }

    public Chart controlBand(Double n, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("control_band", args);
    }

    public Chart processBand() {
        Map<String, Object> args = args();
        return dispatch("process_band", args);
    }

    public Chart processBand(Double n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("process_band", args);
    }

    public Chart processBand(Double n, String color) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        return dispatch("process_band", args);
    }

    public Chart processBand(Double n, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("process_band", args);
    }

    public Chart stdEnvelope() {
        Map<String, Object> args = args();
        return dispatch("std_envelope", args);
    }

    public Chart stdEnvelope(Double n) {
        Map<String, Object> args = args();
        put(args, "n", n);
        return dispatch("std_envelope", args);
    }

    public Chart stdEnvelope(Double n, String color) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        return dispatch("std_envelope", args);
    }

    public Chart stdEnvelope(Double n, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "n", n);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("std_envelope", args);
    }

    public Chart size() {
        Map<String, Object> args = args();
        return dispatch("size", args);
    }

    public Chart size(Integer width) {
        Map<String, Object> args = args();
        put(args, "width", width);
        return dispatch("size", args);
    }

    public Chart size(Integer width, Integer height) {
        Map<String, Object> args = args();
        put(args, "width", width);
        put(args, "height", height);
        return dispatch("size", args);
    }

    public Chart sortBy() {
        Map<String, Object> args = args();
        return dispatch("sort_by", args);
    }

    public Chart sortBy(String order) {
        Map<String, Object> args = args();
        put(args, "order", order);
        return dispatch("sort_by", args);
    }

    public Chart orderBy() {
        Map<String, Object> args = args();
        return dispatch("order_by", args);
    }

    public Chart orderBy(String order) {
        Map<String, Object> args = args();
        put(args, "order", order);
        return dispatch("order_by", args);
    }

    public Chart sort() {
        Map<String, Object> args = args();
        return dispatch("sort", args);
    }

    public Chart sort(String order) {
        Map<String, Object> args = args();
        put(args, "order", order);
        return dispatch("sort", args);
    }

    public Chart sortOrder() {
        Map<String, Object> args = args();
        return dispatch("sort_order", args);
    }

    public Chart sortOrder(String order) {
        Map<String, Object> args = args();
        put(args, "order", order);
        return dispatch("sort_order", args);
    }

    public Chart sparseGrid() {
        Map<String, Object> args = args();
        return dispatch("sparse_grid", args);
    }

    public Chart dashedGrid() {
        Map<String, Object> args = args();
        return dispatch("dashed_grid", args);
    }

    public Chart dottedGrid() {
        Map<String, Object> args = args();
        return dispatch("dotted_grid", args);
    }

    public Chart stamp(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("stamp", args);
    }

    public Chart stamp(String text, Double x) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        return dispatch("stamp", args);
    }

    public Chart stamp(String text, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("stamp", args);
    }

    public Chart stamp(String text, Double x, Double y, Double size) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        return dispatch("stamp", args);
    }

    public Chart stamp(String text, Double x, Double y, Double size, String color) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("stamp", args);
    }

    public Chart stamp(String text, Double x, Double y, Double size, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("stamp", args);
    }

    public Chart bigText(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("big_text", args);
    }

    public Chart bigText(String text, Double x) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        return dispatch("big_text", args);
    }

    public Chart bigText(String text, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("big_text", args);
    }

    public Chart bigText(String text, Double x, Double y, Double size) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        return dispatch("big_text", args);
    }

    public Chart bigText(String text, Double x, Double y, Double size, String color) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("big_text", args);
    }

    public Chart bigText(String text, Double x, Double y, Double size, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("big_text", args);
    }

    public Chart labelStamp(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("label_stamp", args);
    }

    public Chart labelStamp(String text, Double x) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        return dispatch("label_stamp", args);
    }

    public Chart labelStamp(String text, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("label_stamp", args);
    }

    public Chart labelStamp(String text, Double x, Double y, Double size) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        return dispatch("label_stamp", args);
    }

    public Chart labelStamp(String text, Double x, Double y, Double size, String color) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("label_stamp", args);
    }

    public Chart labelStamp(String text, Double x, Double y, Double size, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("label_stamp", args);
    }

    public Chart watermarkText(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("watermark_text", args);
    }

    public Chart watermarkText(String text, Double x) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        return dispatch("watermark_text", args);
    }

    public Chart watermarkText(String text, Double x, Double y) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        return dispatch("watermark_text", args);
    }

    public Chart watermarkText(String text, Double x, Double y, Double size) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        return dispatch("watermark_text", args);
    }

    public Chart watermarkText(String text, Double x, Double y, Double size, String color) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("watermark_text", args);
    }

    public Chart watermarkText(String text, Double x, Double y, Double size, String color, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "x", x);
        put(args, "y", y);
        put(args, "size", size);
        put(args, "color", color);
        put(args, "opacity", opacity);
        return dispatch("watermark_text", args);
    }

    public Chart statsBadge() {
        Map<String, Object> args = args();
        return dispatch("stats_badge", args);
    }

    public Chart statsBadge(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("stats_badge", args);
    }

    public Chart describeBadge() {
        Map<String, Object> args = args();
        return dispatch("describe_badge", args);
    }

    public Chart describeBadge(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("describe_badge", args);
    }

    public Chart kpiStats() {
        Map<String, Object> args = args();
        return dispatch("kpi_stats", args);
    }

    public Chart kpiStats(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("kpi_stats", args);
    }

    public Chart statsPanel() {
        Map<String, Object> args = args();
        return dispatch("stats_panel", args);
    }

    public Chart statsPanel(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("stats_panel", args);
    }

    public Chart summaryBadge() {
        Map<String, Object> args = args();
        return dispatch("summary_badge", args);
    }

    public Chart summaryBadge(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("summary_badge", args);
    }

    public Chart subtitle(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("subtitle", args);
    }

    public Chart sub(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("sub", args);
    }

    public Chart textAngle(int degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("text_angle", args);
    }

    public Chart rotateText(int degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("rotate_text", args);
    }

    public Chart textAuto() {
        Map<String, Object> args = args();
        return dispatch("text_auto", args);
    }

    public Chart textAuto(String format) {
        Map<String, Object> args = args();
        put(args, "format", format);
        return dispatch("text_auto", args);
    }

    public Chart textAuto(String format, String position) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        return dispatch("text_auto", args);
    }

    public Chart textAuto(String format, String position, Integer angle) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        return dispatch("text_auto", args);
    }

    public Chart textAuto(String format, String position, Integer angle, Integer fontSize) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        return dispatch("text_auto", args);
    }

    public Chart textAuto(String format, String position, Integer angle, Integer fontSize, String color) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        put(args, "color", color);
        return dispatch("text_auto", args);
    }

    public Chart autoText() {
        Map<String, Object> args = args();
        return dispatch("auto_text", args);
    }

    public Chart autoText(String format) {
        Map<String, Object> args = args();
        put(args, "format", format);
        return dispatch("auto_text", args);
    }

    public Chart autoText(String format, String position) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        return dispatch("auto_text", args);
    }

    public Chart autoText(String format, String position, Integer angle) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        return dispatch("auto_text", args);
    }

    public Chart autoText(String format, String position, Integer angle, Integer fontSize) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        return dispatch("auto_text", args);
    }

    public Chart autoText(String format, String position, Integer angle, Integer fontSize, String color) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        put(args, "color", color);
        return dispatch("auto_text", args);
    }

    public Chart dataLabels() {
        Map<String, Object> args = args();
        return dispatch("data_labels", args);
    }

    public Chart dataLabels(String format) {
        Map<String, Object> args = args();
        put(args, "format", format);
        return dispatch("data_labels", args);
    }

    public Chart dataLabels(String format, String position) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        return dispatch("data_labels", args);
    }

    public Chart dataLabels(String format, String position, Integer angle) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        return dispatch("data_labels", args);
    }

    public Chart dataLabels(String format, String position, Integer angle, Integer fontSize) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        return dispatch("data_labels", args);
    }

    public Chart dataLabels(String format, String position, Integer angle, Integer fontSize, String color) {
        Map<String, Object> args = args();
        put(args, "format", format);
        put(args, "position", position);
        put(args, "angle", angle);
        put(args, "font_size", fontSize);
        put(args, "color", color);
        return dispatch("data_labels", args);
    }

    public Chart textFont() {
        Map<String, Object> args = args();
        return dispatch("text_font", args);
    }

    public Chart textFont(String family) {
        Map<String, Object> args = args();
        put(args, "family", family);
        return dispatch("text_font", args);
    }

    public Chart textFont(String family, Integer size) {
        Map<String, Object> args = args();
        put(args, "family", family);
        put(args, "size", size);
        return dispatch("text_font", args);
    }

    public Chart textFont(String family, Integer size, String color) {
        Map<String, Object> args = args();
        put(args, "family", family);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("text_font", args);
    }

    public Chart fontText() {
        Map<String, Object> args = args();
        return dispatch("font_text", args);
    }

    public Chart fontText(String family) {
        Map<String, Object> args = args();
        put(args, "family", family);
        return dispatch("font_text", args);
    }

    public Chart fontText(String family, Integer size) {
        Map<String, Object> args = args();
        put(args, "family", family);
        put(args, "size", size);
        return dispatch("font_text", args);
    }

    public Chart fontText(String family, Integer size, String color) {
        Map<String, Object> args = args();
        put(args, "family", family);
        put(args, "size", size);
        put(args, "color", color);
        return dispatch("font_text", args);
    }

    public Chart textPosition(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("text_position", args);
    }

    public Chart textPos(String position) {
        Map<String, Object> args = args();
        put(args, "position", position);
        return dispatch("text_pos", args);
    }

    public Chart thresholdCrossings(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("threshold_crossings", args);
    }

    public Chart thresholdCrossings(double threshold, String upColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        return dispatch("threshold_crossings", args);
    }

    public Chart thresholdCrossings(double threshold, String upColor, String downColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        put(args, "down_color", downColor);
        return dispatch("threshold_crossings", args);
    }

    public Chart crossPoints(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("cross_points", args);
    }

    public Chart crossPoints(double threshold, String upColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        return dispatch("cross_points", args);
    }

    public Chart crossPoints(double threshold, String upColor, String downColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        put(args, "down_color", downColor);
        return dispatch("cross_points", args);
    }

    public Chart crossingMarkers(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("crossing_markers", args);
    }

    public Chart crossingMarkers(double threshold, String upColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        return dispatch("crossing_markers", args);
    }

    public Chart crossingMarkers(double threshold, String upColor, String downColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        put(args, "down_color", downColor);
        return dispatch("crossing_markers", args);
    }

    public Chart thresholdMarkers(double threshold) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        return dispatch("threshold_markers", args);
    }

    public Chart thresholdMarkers(double threshold, String upColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        return dispatch("threshold_markers", args);
    }

    public Chart thresholdMarkers(double threshold, String upColor, String downColor) {
        Map<String, Object> args = args();
        put(args, "threshold", threshold);
        put(args, "up_color", upColor);
        put(args, "down_color", downColor);
        return dispatch("threshold_markers", args);
    }

    public Chart title(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("title", args);
    }

    public Chart titleColor() {
        Map<String, Object> args = args();
        return dispatch("title_color", args);
    }

    public Chart titleColor(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("title_color", args);
    }

    public Chart tc() {
        Map<String, Object> args = args();
        return dispatch("tc", args);
    }

    public Chart tc(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("tc", args);
    }

    public Chart ttlColor() {
        Map<String, Object> args = args();
        return dispatch("ttl_color", args);
    }

    public Chart ttlColor(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("ttl_color", args);
    }

    public Chart titleOffset() {
        Map<String, Object> args = args();
        return dispatch("title_offset", args);
    }

    public Chart titleOffset(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("title_offset", args);
    }

    public Chart titleOffset(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("title_offset", args);
    }

    public Chart moveTitle() {
        Map<String, Object> args = args();
        return dispatch("move_title", args);
    }

    public Chart moveTitle(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("move_title", args);
    }

    public Chart moveTitle(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("move_title", args);
    }

    public Chart shiftTitle() {
        Map<String, Object> args = args();
        return dispatch("shift_title", args);
    }

    public Chart shiftTitle(Integer dx) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        return dispatch("shift_title", args);
    }

    public Chart shiftTitle(Integer dx, Integer dy) {
        Map<String, Object> args = args();
        put(args, "dx", dx);
        put(args, "dy", dy);
        return dispatch("shift_title", args);
    }

    public Chart titleSize(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("title_size", args);
    }

    public Chart ttlSize(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("ttl_size", args);
    }

    public Chart trace() {
        Map<String, Object> args = args();
        return dispatch("trace", args);
    }

    public Chart trace(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("trace", args);
    }

    public Chart trace(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("trace", args);
    }

    public Chart addLine() {
        Map<String, Object> args = args();
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("add_line", args);
    }

    public Chart addLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("add_line", args);
    }

    public Chart annotateLine() {
        Map<String, Object> args = args();
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("annotate_line", args);
    }

    public Chart annotateLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("annotate_line", args);
    }

    public Chart draw() {
        Map<String, Object> args = args();
        return dispatch("draw", args);
    }

    public Chart draw(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("draw", args);
    }

    public Chart draw(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("draw", args);
    }

    public Chart drawLine() {
        Map<String, Object> args = args();
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("draw_line", args);
    }

    public Chart drawLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("draw_line", args);
    }

    public Chart guideline() {
        Map<String, Object> args = args();
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("guideline", args);
    }

    public Chart guideline(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("guideline", args);
    }

    public Chart line() {
        Map<String, Object> args = args();
        return dispatch("line", args);
    }

    public Chart line(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("line", args);
    }

    public Chart line(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("line", args);
    }

    public Chart markerLine() {
        Map<String, Object> args = args();
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("marker_line", args);
    }

    public Chart markerLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("marker_line", args);
    }

    public Chart overlayLine() {
        Map<String, Object> args = args();
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("overlay_line", args);
    }

    public Chart overlayLine(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("overlay_line", args);
    }

    public Chart rule() {
        Map<String, Object> args = args();
        return dispatch("rule", args);
    }

    public Chart rule(Double x1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2, String color) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2, String color, String dash) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        return dispatch("rule", args);
    }

    public Chart rule(Double x1, Double y1, Double x2, Double y2, String color, String dash, Double width, Boolean vertical, double[] values) {
        Map<String, Object> args = args();
        put(args, "x1", x1);
        put(args, "y1", y1);
        put(args, "x2", x2);
        put(args, "y2", y2);
        put(args, "color", color);
        put(args, "dash", dash);
        put(args, "width", width);
        put(args, "vertical", vertical);
        put(args, "values", values);
        return dispatch("rule", args);
    }

    public Chart trendline() {
        Map<String, Object> args = args();
        return dispatch("trendline", args);
    }

    public Chart trendline(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("trendline", args);
    }

    public Chart trendline(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("trendline", args);
    }

    public Chart regline() {
        Map<String, Object> args = args();
        return dispatch("regline", args);
    }

    public Chart regline(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("regline", args);
    }

    public Chart regline(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("regline", args);
    }

    public Chart trend() {
        Map<String, Object> args = args();
        return dispatch("trend", args);
    }

    public Chart trend(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("trend", args);
    }

    public Chart trend(String color, Double width) {
        Map<String, Object> args = args();
        put(args, "color", color);
        put(args, "width", width);
        return dispatch("trend", args);
    }

    public Chart turningPoints() {
        Map<String, Object> args = args();
        return dispatch("turning_points", args);
    }

    public Chart turningPoints(String peakColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        return dispatch("turning_points", args);
    }

    public Chart turningPoints(String peakColor, String troughColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        put(args, "trough_color", troughColor);
        return dispatch("turning_points", args);
    }

    public Chart localExtrema() {
        Map<String, Object> args = args();
        return dispatch("local_extrema", args);
    }

    public Chart localExtrema(String peakColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        return dispatch("local_extrema", args);
    }

    public Chart localExtrema(String peakColor, String troughColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        put(args, "trough_color", troughColor);
        return dispatch("local_extrema", args);
    }

    public Chart peakFinder() {
        Map<String, Object> args = args();
        return dispatch("peak_finder", args);
    }

    public Chart peakFinder(String peakColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        return dispatch("peak_finder", args);
    }

    public Chart peakFinder(String peakColor, String troughColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        put(args, "trough_color", troughColor);
        return dispatch("peak_finder", args);
    }

    public Chart peaksTroughs() {
        Map<String, Object> args = args();
        return dispatch("peaks_troughs", args);
    }

    public Chart peaksTroughs(String peakColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        return dispatch("peaks_troughs", args);
    }

    public Chart peaksTroughs(String peakColor, String troughColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        put(args, "trough_color", troughColor);
        return dispatch("peaks_troughs", args);
    }

    public Chart swingPoints() {
        Map<String, Object> args = args();
        return dispatch("swing_points", args);
    }

    public Chart swingPoints(String peakColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        return dispatch("swing_points", args);
    }

    public Chart swingPoints(String peakColor, String troughColor) {
        Map<String, Object> args = args();
        put(args, "peak_color", peakColor);
        put(args, "trough_color", troughColor);
        return dispatch("swing_points", args);
    }

    public Chart uniformText() {
        Map<String, Object> args = args();
        return dispatch("uniform_text", args);
    }

    public Chart uniformText(Integer minSize) {
        Map<String, Object> args = args();
        put(args, "min_size", minSize);
        return dispatch("uniform_text", args);
    }

    public Chart uniformText(Integer minSize, String mode) {
        Map<String, Object> args = args();
        put(args, "min_size", minSize);
        put(args, "mode", mode);
        return dispatch("uniform_text", args);
    }

    public Chart uniform() {
        Map<String, Object> args = args();
        return dispatch("uniform", args);
    }

    public Chart uniform(Integer minSize) {
        Map<String, Object> args = args();
        put(args, "min_size", minSize);
        return dispatch("uniform", args);
    }

    public Chart uniform(Integer minSize, String mode) {
        Map<String, Object> args = args();
        put(args, "min_size", minSize);
        put(args, "mode", mode);
        return dispatch("uniform", args);
    }

    public Chart valueLabels() {
        Map<String, Object> args = args();
        return dispatch("value_labels", args);
    }

    public Chart valueLabels(Integer decimals) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        return dispatch("value_labels", args);
    }

    public Chart valueLabels(Integer decimals, String color) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        put(args, "color", color);
        return dispatch("value_labels", args);
    }

    public Chart barLabels() {
        Map<String, Object> args = args();
        return dispatch("bar_labels", args);
    }

    public Chart barLabels(Integer decimals) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        return dispatch("bar_labels", args);
    }

    public Chart barLabels(Integer decimals, String color) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        put(args, "color", color);
        return dispatch("bar_labels", args);
    }

    public Chart vlabels() {
        Map<String, Object> args = args();
        return dispatch("vlabels", args);
    }

    public Chart vlabels(Integer decimals) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        return dispatch("vlabels", args);
    }

    public Chart vlabels(Integer decimals, String color) {
        Map<String, Object> args = args();
        put(args, "decimals", decimals);
        put(args, "color", color);
        return dispatch("vlabels", args);
    }

    public Chart voidBg() {
        Map<String, Object> args = args();
        return dispatch("void_bg", args);
    }

    public Chart voidBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("void_bg", args);
    }

    public Chart cosmosBg() {
        Map<String, Object> args = args();
        return dispatch("cosmos_bg", args);
    }

    public Chart cosmosBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("cosmos_bg", args);
    }

    public Chart darkBg() {
        Map<String, Object> args = args();
        return dispatch("dark_bg", args);
    }

    public Chart darkBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("dark_bg", args);
    }

    public Chart nightBg() {
        Map<String, Object> args = args();
        return dispatch("night_bg", args);
    }

    public Chart nightBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("night_bg", args);
    }

    public Chart spaceBg() {
        Map<String, Object> args = args();
        return dispatch("space_bg", args);
    }

    public Chart spaceBg(String color) {
        Map<String, Object> args = args();
        put(args, "color", color);
        return dispatch("space_bg", args);
    }

    public Chart vstack(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("vstack", args);
    }

    public Chart vstack(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("vstack", args);
    }

    public Chart rows(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("rows", args);
    }

    public Chart rows(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("rows", args);
    }

    public Chart stack(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("stack", args);
    }

    public Chart stack(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("stack", args);
    }

    public Chart twoRow(Chart other) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        return dispatch("two_row", args);
    }

    public Chart twoRow(Chart other, Integer gap) {
        Map<String, Object> args = args();
        put(args, "other", other == null ? null : other.getHtml());
        put(args, "gap", gap);
        return dispatch("two_row", args);
    }

    public Chart watermark(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("watermark", args);
    }

    public Chart watermark(String text, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "opacity", opacity);
        return dispatch("watermark", args);
    }

    public Chart wm(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("wm", args);
    }

    public Chart wm(String text, Double opacity) {
        Map<String, Object> args = args();
        put(args, "text", text);
        put(args, "opacity", opacity);
        return dispatch("wm", args);
    }

    public Chart widthPx(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("width_px", args);
    }

    public Chart width(int px) {
        Map<String, Object> args = args();
        put(args, "px", px);
        return dispatch("width", args);
    }

    public Chart xLabel(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("x_label", args);
    }

    public Chart xLabelsRotation() {
        Map<String, Object> args = args();
        return dispatch("x_labels_rotation", args);
    }

    public Chart xLabelsRotation(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("x_labels_rotation", args);
    }

    public Chart rotateXLabels() {
        Map<String, Object> args = args();
        return dispatch("rotate_x_labels", args);
    }

    public Chart rotateXLabels(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("rotate_x_labels", args);
    }

    public Chart tiltX() {
        Map<String, Object> args = args();
        return dispatch("tilt_x", args);
    }

    public Chart tiltX(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("tilt_x", args);
    }

    public Chart xLabelAngle() {
        Map<String, Object> args = args();
        return dispatch("x_label_angle", args);
    }

    public Chart xLabelAngle(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("x_label_angle", args);
    }

    public Chart yLabel(String text) {
        Map<String, Object> args = args();
        put(args, "text", text);
        return dispatch("y_label", args);
    }

    public Chart yLabelsRotation() {
        Map<String, Object> args = args();
        return dispatch("y_labels_rotation", args);
    }

    public Chart yLabelsRotation(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("y_labels_rotation", args);
    }

    public Chart rotateYLabels() {
        Map<String, Object> args = args();
        return dispatch("rotate_y_labels", args);
    }

    public Chart rotateYLabels(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("rotate_y_labels", args);
    }

    public Chart tiltY() {
        Map<String, Object> args = args();
        return dispatch("tilt_y", args);
    }

    public Chart tiltY(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("tilt_y", args);
    }

    public Chart yLabelAngle() {
        Map<String, Object> args = args();
        return dispatch("y_label_angle", args);
    }

    public Chart yLabelAngle(Integer degrees) {
        Map<String, Object> args = args();
        put(args, "degrees", degrees);
        return dispatch("y_label_angle", args);
    }

    public Chart zoom() {
        Map<String, Object> args = args();
        return dispatch("zoom", args);
    }

    public Chart magnify() {
        Map<String, Object> args = args();
        return dispatch("magnify", args);
    }

    public Chart zscoreHeat() {
        Map<String, Object> args = args();
        return dispatch("zscore_heat", args);
    }

    public Chart heatbars() {
        Map<String, Object> args = args();
        return dispatch("heatbars", args);
    }

    public Chart zheat() {
        Map<String, Object> args = args();
        return dispatch("zheat", args);
    }
}

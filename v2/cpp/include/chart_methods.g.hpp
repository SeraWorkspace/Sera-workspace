#pragma once
#include <charconv>
#include <optional>
#include <string>
#include <vector>

namespace seraplot {
namespace detail {

class JsonArgs {
public:
    void number(const char* key, double value) {
        char buf[32];
        auto end = std::to_chars(buf, buf + sizeof(buf), value).ptr;
        raw(key, std::string(buf, end));
    }

    void integer(const char* key, long long value) { raw(key, std::to_string(value)); }

    void boolean(const char* key, bool value) { raw(key, value ? "true" : "false"); }

    void text(const char* key, const std::string& value) { raw(key, quote(value)); }

    template <class C>
    void chart(const char* key, C& value) { raw(key, quote(value.html())); }

    template <class T>
    void list(const char* key, const std::vector<T>& values) {
        std::string out = "[";
        for (size_t i = 0; i < values.size(); ++i) {
            if (i) out += ",";
            out += item(values[i]);
        }
        raw(key, out + "]");
    }

    std::string str() const { return "{" + body_ + "}"; }

private:
    std::string body_;

    void raw(const char* key, const std::string& json) {
        if (!body_.empty()) body_ += ",";
        body_ += quote(key) + ":" + json;
    }

    static std::string item(double value) {
        char buf[32];
        auto end = std::to_chars(buf, buf + sizeof(buf), value).ptr;
        return std::string(buf, end);
    }

    static std::string item(long long value) { return std::to_string(value); }

    static std::string item(const std::string& value) { return quote(value); }

    template <class T>
    static std::string item(const std::vector<T>& values) {
        std::string out = "[";
        for (size_t i = 0; i < values.size(); ++i) {
            if (i) out += ",";
            out += item(values[i]);
        }
        return out + "]";
    }

    static std::string quote(const std::string& value) {
        std::string out = "\"";
        for (char c : value) {
            switch (c) {
                case '"': out += "\\\""; break;
                case '\\': out += "\\\\"; break;
                case '\n': out += "\\n"; break;
                case '\r': out += "\\r"; break;
                case '\t': out += "\\t"; break;
                default: out += c;
            }
        }
        return out + "\"";
    }
};

}

template <class Self>
class ChartMethods {
public:

    Self& a11y(std::optional<std::string> title = std::nullopt, std::optional<std::string> desc = std::nullopt) {
        detail::JsonArgs args;
        if (title) args.text("title", *title);
        if (desc) args.text("desc", *desc);
        return self().call("a11y", args.str());
    }

    Self& accessibility(std::optional<std::string> title = std::nullopt, std::optional<std::string> desc = std::nullopt) {
        detail::JsonArgs args;
        if (title) args.text("title", *title);
        if (desc) args.text("desc", *desc);
        return self().call("accessibility", args.str());
    }

    Self& aria(std::optional<std::string> title = std::nullopt, std::optional<std::string> desc = std::nullopt) {
        detail::JsonArgs args;
        if (title) args.text("title", *title);
        if (desc) args.text("desc", *desc);
        return self().call("aria", args.str());
    }

    Self& addMedia(const std::string& kind, const std::string& src, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> width = std::nullopt, std::optional<double> height = std::nullopt, std::optional<std::string> shape = std::nullopt, std::optional<double> opacity = std::nullopt, std::optional<std::string> anchor = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<double> dx = std::nullopt, std::optional<double> dy = std::nullopt, std::optional<bool> draggable = std::nullopt) {
        detail::JsonArgs args;
        args.text("kind", kind);
        args.text("src", src);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (width) args.number("width", *width);
        if (height) args.number("height", *height);
        if (shape) args.text("shape", *shape);
        if (opacity) args.number("opacity", *opacity);
        if (anchor) args.text("anchor", *anchor);
        if (position) args.text("position", *position);
        if (dx) args.number("dx", *dx);
        if (dy) args.number("dy", *dy);
        if (draggable) args.boolean("draggable", *draggable);
        return self().call("add_media", args.str());
    }

    Self& addImage(const std::string& kind, const std::string& src, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> width = std::nullopt, std::optional<double> height = std::nullopt, std::optional<std::string> shape = std::nullopt, std::optional<double> opacity = std::nullopt, std::optional<std::string> anchor = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<double> dx = std::nullopt, std::optional<double> dy = std::nullopt, std::optional<bool> draggable = std::nullopt) {
        detail::JsonArgs args;
        args.text("kind", kind);
        args.text("src", src);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (width) args.number("width", *width);
        if (height) args.number("height", *height);
        if (shape) args.text("shape", *shape);
        if (opacity) args.number("opacity", *opacity);
        if (anchor) args.text("anchor", *anchor);
        if (position) args.text("position", *position);
        if (dx) args.number("dx", *dx);
        if (dy) args.number("dy", *dy);
        if (draggable) args.boolean("draggable", *draggable);
        return self().call("add_image", args.str());
    }

    Self& attachMedia(const std::string& kind, const std::string& src, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> width = std::nullopt, std::optional<double> height = std::nullopt, std::optional<std::string> shape = std::nullopt, std::optional<double> opacity = std::nullopt, std::optional<std::string> anchor = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<double> dx = std::nullopt, std::optional<double> dy = std::nullopt, std::optional<bool> draggable = std::nullopt) {
        detail::JsonArgs args;
        args.text("kind", kind);
        args.text("src", src);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (width) args.number("width", *width);
        if (height) args.number("height", *height);
        if (shape) args.text("shape", *shape);
        if (opacity) args.number("opacity", *opacity);
        if (anchor) args.text("anchor", *anchor);
        if (position) args.text("position", *position);
        if (dx) args.number("dx", *dx);
        if (dy) args.number("dy", *dy);
        if (draggable) args.boolean("draggable", *draggable);
        return self().call("attach_media", args.str());
    }

    Self& media(const std::string& kind, const std::string& src, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> width = std::nullopt, std::optional<double> height = std::nullopt, std::optional<std::string> shape = std::nullopt, std::optional<double> opacity = std::nullopt, std::optional<std::string> anchor = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<double> dx = std::nullopt, std::optional<double> dy = std::nullopt, std::optional<bool> draggable = std::nullopt) {
        detail::JsonArgs args;
        args.text("kind", kind);
        args.text("src", src);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (width) args.number("width", *width);
        if (height) args.number("height", *height);
        if (shape) args.text("shape", *shape);
        if (opacity) args.number("opacity", *opacity);
        if (anchor) args.text("anchor", *anchor);
        if (position) args.text("position", *position);
        if (dx) args.number("dx", *dx);
        if (dy) args.number("dy", *dy);
        if (draggable) args.boolean("draggable", *draggable);
        return self().call("media", args.str());
    }

    Self& overlayMedia(const std::string& kind, const std::string& src, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> width = std::nullopt, std::optional<double> height = std::nullopt, std::optional<std::string> shape = std::nullopt, std::optional<double> opacity = std::nullopt, std::optional<std::string> anchor = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<double> dx = std::nullopt, std::optional<double> dy = std::nullopt, std::optional<bool> draggable = std::nullopt) {
        detail::JsonArgs args;
        args.text("kind", kind);
        args.text("src", src);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (width) args.number("width", *width);
        if (height) args.number("height", *height);
        if (shape) args.text("shape", *shape);
        if (opacity) args.number("opacity", *opacity);
        if (anchor) args.text("anchor", *anchor);
        if (position) args.text("position", *position);
        if (dx) args.number("dx", *dx);
        if (dy) args.number("dy", *dy);
        if (draggable) args.boolean("draggable", *draggable);
        return self().call("overlay_media", args.str());
    }

    Self& animate(std::optional<long long> duration = std::nullopt) {
        detail::JsonArgs args;
        if (duration) args.integer("duration", *duration);
        return self().call("animate", args.str());
    }

    Self& animation(std::optional<long long> duration = std::nullopt) {
        detail::JsonArgs args;
        if (duration) args.integer("duration", *duration);
        return self().call("animation", args.str());
    }

    Self& annotateGap(long long idx1, long long idx2, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("idx1", idx1);
        args.integer("idx2", idx2);
        if (color) args.text("color", *color);
        return self().call("annotate_gap", args.str());
    }

    Self& bracketDiff(long long idx1, long long idx2, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("idx1", idx1);
        args.integer("idx2", idx2);
        if (color) args.text("color", *color);
        return self().call("bracket_diff", args.str());
    }

    Self& compareBars(long long idx1, long long idx2, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("idx1", idx1);
        args.integer("idx2", idx2);
        if (color) args.text("color", *color);
        return self().call("compare_bars", args.str());
    }

    Self& deltaBracket(long long idx1, long long idx2, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("idx1", idx1);
        args.integer("idx2", idx2);
        if (color) args.text("color", *color);
        return self().call("delta_bracket", args.str());
    }

    Self& gapAnnotation(long long idx1, long long idx2, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("idx1", idx1);
        args.integer("idx2", idx2);
        if (color) args.text("color", *color);
        return self().call("gap_annotation", args.str());
    }

    Self& annotateMax(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("annotate_max", args.str());
    }

    Self& annMax(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("ann_max", args.str());
    }

    Self& markMax(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("mark_max", args.str());
    }

    Self& annotateMin(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("annotate_min", args.str());
    }

    Self& annMin(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("ann_min", args.str());
    }

    Self& markMin(std::optional<std::string> label = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (label) args.text("label", *label);
        if (color) args.text("color", *color);
        return self().call("mark_min", args.str());
    }

    Self& applyColorBindings() {
        detail::JsonArgs args;
        return self().call("apply_color_bindings", args.str());
    }

    Self& applyBindings() {
        detail::JsonArgs args;
        return self().call("apply_bindings", args.str());
    }

    Self& colorFromBindings() {
        detail::JsonArgs args;
        return self().call("color_from_bindings", args.str());
    }

    Self& axisLabelAngle(std::optional<long long> xAngle = std::nullopt, std::optional<long long> yAngle = std::nullopt) {
        detail::JsonArgs args;
        if (xAngle) args.integer("x_angle", *xAngle);
        if (yAngle) args.integer("y_angle", *yAngle);
        return self().call("axis_label_angle", args.str());
    }

    Self& labelAngle(std::optional<long long> xAngle = std::nullopt, std::optional<long long> yAngle = std::nullopt) {
        detail::JsonArgs args;
        if (xAngle) args.integer("x_angle", *xAngle);
        if (yAngle) args.integer("y_angle", *yAngle);
        return self().call("label_angle", args.str());
    }

    Self& tickAngle(std::optional<long long> xAngle = std::nullopt, std::optional<long long> yAngle = std::nullopt) {
        detail::JsonArgs args;
        if (xAngle) args.integer("x_angle", *xAngle);
        if (yAngle) args.integer("y_angle", *yAngle);
        return self().call("tick_angle", args.str());
    }

    Self& barGap(std::optional<double> ratio = std::nullopt) {
        detail::JsonArgs args;
        if (ratio) args.number("ratio", *ratio);
        return self().call("bar_gap", args.str());
    }

    Self& gap(std::optional<double> ratio = std::nullopt) {
        detail::JsonArgs args;
        if (ratio) args.number("ratio", *ratio);
        return self().call("gap", args.str());
    }

    Self& barScale(const std::vector<double>& factors) {
        detail::JsonArgs args;
        args.list("factors", factors);
        return self().call("bar_scale", args.str());
    }

    Self& barHeights(const std::vector<double>& factors) {
        detail::JsonArgs args;
        args.list("factors", factors);
        return self().call("bar_heights", args.str());
    }

    Self& scaleBars(const std::vector<double>& factors) {
        detail::JsonArgs args;
        args.list("factors", factors);
        return self().call("scale_bars", args.str());
    }

    Self& visualScale(const std::vector<double>& factors) {
        detail::JsonArgs args;
        args.list("factors", factors);
        return self().call("visual_scale", args.str());
    }

    Self& borderRadius(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("border_radius", args.str());
    }

    Self& corners(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("corners", args.str());
    }

    Self& radius(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("radius", args.str());
    }

    Self& boxAnnotate(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("box_annotate", args.str());
    }

    Self& boxplot(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("boxplot", args.str());
    }

    Self& cadrage(const std::vector<std::string>& cols, std::optional<std::vector<std::string>> rows = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("cols", cols);
        if (rows) args.list("rows", *rows);
        if (color) args.text("color", *color);
        return self().call("cadrage", args.str());
    }

    Self& clusterFrame(const std::vector<std::string>& cols, std::optional<std::vector<std::string>> rows = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("cols", cols);
        if (rows) args.list("rows", *rows);
        if (color) args.text("color", *color);
        return self().call("cluster_frame", args.str());
    }

    Self& frameCols(const std::vector<std::string>& cols, std::optional<std::vector<std::string>> rows = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("cols", cols);
        if (rows) args.list("rows", *rows);
        if (color) args.text("color", *color);
        return self().call("frame_cols", args.str());
    }

    Self& highlightCols(const std::vector<std::string>& cols, std::optional<std::vector<std::string>> rows = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("cols", cols);
        if (rows) args.list("rows", *rows);
        if (color) args.text("color", *color);
        return self().call("highlight_cols", args.str());
    }

    Self& callout(long long index, const std::string& text, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        args.text("text", text);
        if (color) args.text("color", *color);
        return self().call("callout", args.str());
    }

    Self& annotate(long long index, const std::string& text, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        args.text("text", text);
        if (color) args.text("color", *color);
        return self().call("annotate", args.str());
    }

    Self& flagPoint(long long index, const std::string& text, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        args.text("text", text);
        if (color) args.text("color", *color);
        return self().call("flag_point", args.str());
    }

    Self& pointOut(long long index, const std::string& text, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        args.text("text", text);
        if (color) args.text("color", *color);
        return self().call("point_out", args.str());
    }

    Self& speechBubble(long long index, const std::string& text, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        args.text("text", text);
        if (color) args.text("color", *color);
        return self().call("speech_bubble", args.str());
    }

    Self& caption(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("caption", args.str());
    }

    Self& footnote(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("footnote", args.str());
    }

    Self& changePoints(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("change_points", args.str());
    }

    Self& regimeChange(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("regime_change", args.str());
    }

    Self& spikeDetector(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("spike_detector", args.str());
    }

    Self& cluster(double eps, std::optional<long long> minSamples = std::nullopt) {
        detail::JsonArgs args;
        args.number("eps", eps);
        if (minSamples) args.integer("min_samples", *minSamples);
        return self().call("cluster", args.str());
    }

    Self& dbscan(double eps, std::optional<long long> minSamples = std::nullopt) {
        detail::JsonArgs args;
        args.number("eps", eps);
        if (minSamples) args.integer("min_samples", *minSamples);
        return self().call("dbscan", args.str());
    }

    Self& colorDensity() {
        detail::JsonArgs args;
        return self().call("color_density", args.str());
    }

    Self& densityColor() {
        detail::JsonArgs args;
        return self().call("density_color", args.str());
    }

    Self& gradientByValue() {
        detail::JsonArgs args;
        return self().call("gradient_by_value", args.str());
    }

    Self& colorHex(const std::string& color) {
        detail::JsonArgs args;
        args.text("color", color);
        return self().call("color_hex", args.str());
    }

    Self& colorbar(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("colorbar", args.str());
    }

    Self& colorLegend(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("color_legend", args.str());
    }

    Self& colorScale(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("color_scale", args.str());
    }

    Self& heatLegend(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("heat_legend", args.str());
    }

    Self& compareTicker() {
        detail::JsonArgs args;
        return self().call("compare_ticker", args.str());
    }

    Self& cmpTicker() {
        detail::JsonArgs args;
        return self().call("cmp_ticker", args.str());
    }

    Self& compose(Self& other, std::optional<std::string> blend = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (blend) args.text("blend", *blend);
        return self().call("compose", args.str());
    }

    Self& blend(Self& other, std::optional<std::string> blend = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (blend) args.text("blend", *blend);
        return self().call("blend", args.str());
    }

    Self& layerOn(Self& other, std::optional<std::string> blend = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (blend) args.text("blend", *blend);
        return self().call("layer_on", args.str());
    }

    Self& overlay(Self& other, std::optional<std::string> blend = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (blend) args.text("blend", *blend);
        return self().call("overlay", args.str());
    }

    Self& cornerRadiusBars(const std::string& radius) {
        detail::JsonArgs args;
        args.text("radius", radius);
        return self().call("corner_radius_bars", args.str());
    }

    Self& barRadius(const std::string& radius) {
        detail::JsonArgs args;
        args.text("radius", radius);
        return self().call("bar_radius", args.str());
    }

    Self& correlationBadge(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("correlation_badge", args.str());
    }

    Self& corr(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("corr", args.str());
    }

    Self& crosshair() {
        detail::JsonArgs args;
        return self().call("crosshair", args.str());
    }

    Self& xhair() {
        detail::JsonArgs args;
        return self().call("xhair", args.str());
    }

    Self& cspSafe() {
        detail::JsonArgs args;
        return self().call("csp_safe", args.str());
    }

    Self& safeCsp() {
        detail::JsonArgs args;
        return self().call("safe_csp", args.str());
    }

    Self& cumulativeLine(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("cumulative_line", args.str());
    }

    Self& cumline(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("cumline", args.str());
    }

    Self& cutBars(std::optional<double> step = std::nullopt, std::optional<long long> gap = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        if (gap) args.integer("gap", *gap);
        if (color) args.text("color", *color);
        return self().call("cut_bars", args.str());
    }

    Self& barsCut(std::optional<double> step = std::nullopt, std::optional<long long> gap = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        if (gap) args.integer("gap", *gap);
        if (color) args.text("color", *color);
        return self().call("bars_cut", args.str());
    }

    Self& tufteBars(std::optional<double> step = std::nullopt, std::optional<long long> gap = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        if (gap) args.integer("gap", *gap);
        if (color) args.text("color", *color);
        return self().call("tufte_bars", args.str());
    }

    Self& unitBars(std::optional<double> step = std::nullopt, std::optional<long long> gap = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        if (gap) args.integer("gap", *gap);
        if (color) args.text("color", *color);
        return self().call("unit_bars", args.str());
    }

    Self& deltaLabels(std::optional<std::string> posColor = std::nullopt, std::optional<std::string> negColor = std::nullopt) {
        detail::JsonArgs args;
        if (posColor) args.text("pos_color", *posColor);
        if (negColor) args.text("neg_color", *negColor);
        return self().call("delta_labels", args.str());
    }

    Self& deltas(std::optional<std::string> posColor = std::nullopt, std::optional<std::string> negColor = std::nullopt) {
        detail::JsonArgs args;
        if (posColor) args.text("pos_color", *posColor);
        if (negColor) args.text("neg_color", *negColor);
        return self().call("deltas", args.str());
    }

    Self& pctChange(std::optional<std::string> posColor = std::nullopt, std::optional<std::string> negColor = std::nullopt) {
        detail::JsonArgs args;
        if (posColor) args.text("pos_color", *posColor);
        if (negColor) args.text("neg_color", *negColor);
        return self().call("pct_change", args.str());
    }

    Self& desaturate(std::optional<std::vector<long long>> indices = std::nullopt, std::optional<double> factor = std::nullopt) {
        detail::JsonArgs args;
        if (indices) args.list("indices", *indices);
        if (factor) args.number("factor", *factor);
        return self().call("desaturate", args.str());
    }

    Self& desat(std::optional<std::vector<long long>> indices = std::nullopt, std::optional<double> factor = std::nullopt) {
        detail::JsonArgs args;
        if (indices) args.list("indices", *indices);
        if (factor) args.number("factor", *factor);
        return self().call("desat", args.str());
    }

    Self& grayscaleElements(std::optional<std::vector<long long>> indices = std::nullopt, std::optional<double> factor = std::nullopt) {
        detail::JsonArgs args;
        if (indices) args.list("indices", *indices);
        if (factor) args.number("factor", *factor);
        return self().call("grayscale_elements", args.str());
    }

    Self& despine() {
        detail::JsonArgs args;
        return self().call("despine", args.str());
    }

    Self& noSpines() {
        detail::JsonArgs args;
        return self().call("no_spines", args.str());
    }

    Self& dev() {
        detail::JsonArgs args;
        return self().call("dev", args.str());
    }

    Self& devmode() {
        detail::JsonArgs args;
        return self().call("devmode", args.str());
    }

    Self& inspector() {
        detail::JsonArgs args;
        return self().call("inspector", args.str());
    }

    Self& layoutInspector() {
        detail::JsonArgs args;
        return self().call("layout_inspector", args.str());
    }

    Self& diffFromMean(std::optional<std::string> posColor = std::nullopt, std::optional<std::string> negColor = std::nullopt) {
        detail::JsonArgs args;
        if (posColor) args.text("pos_color", *posColor);
        if (negColor) args.text("neg_color", *negColor);
        return self().call("diff_from_mean", args.str());
    }

    Self& meanDiff(std::optional<std::string> posColor = std::nullopt, std::optional<std::string> negColor = std::nullopt) {
        detail::JsonArgs args;
        if (posColor) args.text("pos_color", *posColor);
        if (negColor) args.text("neg_color", *negColor);
        return self().call("mean_diff", args.str());
    }

    Self& dimAbove(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_above", args.str());
    }

    Self& aboveThreshold(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("above_threshold", args.str());
    }

    Self& dimHigh(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_high", args.str());
    }

    Self& dimOver(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_over", args.str());
    }

    Self& fadeAbove(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fade_above", args.str());
    }

    Self& fadeOver(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fade_over", args.str());
    }

    Self& focusBelow(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("focus_below", args.str());
    }

    Self& highlightBelow(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("highlight_below", args.str());
    }

    Self& dimBelow(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_below", args.str());
    }

    Self& belowThreshold(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("below_threshold", args.str());
    }

    Self& dimLow(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_low", args.str());
    }

    Self& dimUnder(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_under", args.str());
    }

    Self& fadeBelow(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fade_below", args.str());
    }

    Self& fadeUnder(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fade_under", args.str());
    }

    Self& focusAbove(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("focus_above", args.str());
    }

    Self& highlightAbove(double threshold, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (opacity) args.number("opacity", *opacity);
        return self().call("highlight_above", args.str());
    }

    Self& dimOthers(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_others", args.str());
    }

    Self& dimRest(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("dim_rest", args.str());
    }

    Self& downscale(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("downscale", args.str());
    }

    Self& fadeOthers(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fade_others", args.str());
    }

    Self& focus(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("focus", args.str());
    }

    Self& highlightTop(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("highlight_top", args.str());
    }

    Self& isolate(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("isolate", args.str());
    }

    Self& keepOnly(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("keep_only", args.str());
    }

    Self& showOnly(const std::vector<long long>& keep, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.list("keep", keep);
        if (opacity) args.number("opacity", *opacity);
        return self().call("show_only", args.str());
    }

    Self& downsample(std::optional<long long> n = std::nullopt, std::optional<std::string> method = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.integer("n", *n);
        if (method) args.text("method", *method);
        return self().call("downsample", args.str());
    }

    Self& decimate(std::optional<long long> n = std::nullopt, std::optional<std::string> method = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.integer("n", *n);
        if (method) args.text("method", *method);
        return self().call("decimate", args.str());
    }

    Self& lod(std::optional<long long> n = std::nullopt, std::optional<std::string> method = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.integer("n", *n);
        if (method) args.text("method", *method);
        return self().call("lod", args.str());
    }

    Self& drawTool(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("draw_tool", args.str());
    }

    Self& annotateTool(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("annotate_tool", args.str());
    }

    Self& paintbrush(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("paintbrush", args.str());
    }

    Self& pen(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("pen", args.str());
    }

    Self& sketch(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("sketch", args.str());
    }

    Self& whiteboard(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("whiteboard", args.str());
    }

    Self& errorBars(double margin, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.number("margin", margin);
        if (color) args.text("color", *color);
        return self().call("error_bars", args.str());
    }

    Self& errorbar(double margin, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.number("margin", margin);
        if (color) args.text("color", *color);
        return self().call("errorbar", args.str());
    }

    Self& eventMarkers(const std::vector<long long>& indices, const std::vector<std::string>& labels, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("indices", indices);
        args.list("labels", labels);
        if (color) args.text("color", *color);
        return self().call("event_markers", args.str());
    }

    Self& annotateEvents(const std::vector<long long>& indices, const std::vector<std::string>& labels, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("indices", indices);
        args.list("labels", labels);
        if (color) args.text("color", *color);
        return self().call("annotate_events", args.str());
    }

    Self& eventLines(const std::vector<long long>& indices, const std::vector<std::string>& labels, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("indices", indices);
        args.list("labels", labels);
        if (color) args.text("color", *color);
        return self().call("event_lines", args.str());
    }

    Self& markEvents(const std::vector<long long>& indices, const std::vector<std::string>& labels, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("indices", indices);
        args.list("labels", labels);
        if (color) args.text("color", *color);
        return self().call("mark_events", args.str());
    }

    Self& milestones(const std::vector<long long>& indices, const std::vector<std::string>& labels, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.list("indices", indices);
        args.list("labels", labels);
        if (color) args.text("color", *color);
        return self().call("milestones", args.str());
    }

    Self& exportButton() {
        detail::JsonArgs args;
        return self().call("export_button", args.str());
    }

    Self& downloadButton() {
        detail::JsonArgs args;
        return self().call("download_button", args.str());
    }

    Self& exportBtn() {
        detail::JsonArgs args;
        return self().call("export_btn", args.str());
    }

    Self& withExportButton() {
        detail::JsonArgs args;
        return self().call("with_export_button", args.str());
    }

    Self& fillBetween(std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fill_between", args.str());
    }

    Self& areaFill(std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("area_fill", args.str());
    }

    Self& fillArea(std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fill_area", args.str());
    }

    Self& flip() {
        detail::JsonArgs args;
        return self().call("flip", args.str());
    }

    Self& swapAxes() {
        detail::JsonArgs args;
        return self().call("swap_axes", args.str());
    }

    Self& transpose() {
        detail::JsonArgs args;
        return self().call("transpose", args.str());
    }

    Self& flourish(std::optional<double> density = std::nullopt, std::optional<long long> seed = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (density) args.number("density", *density);
        if (seed) args.integer("seed", *seed);
        if (color) args.text("color", *color);
        return self().call("flourish", args.str());
    }

    Self& dots(std::optional<double> density = std::nullopt, std::optional<long long> seed = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (density) args.number("density", *density);
        if (seed) args.integer("seed", *seed);
        if (color) args.text("color", *color);
        return self().call("dots", args.str());
    }

    Self& grain(std::optional<double> density = std::nullopt, std::optional<long long> seed = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (density) args.number("density", *density);
        if (seed) args.integer("seed", *seed);
        if (color) args.text("color", *color);
        return self().call("grain", args.str());
    }

    Self& particles(std::optional<double> density = std::nullopt, std::optional<long long> seed = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (density) args.number("density", *density);
        if (seed) args.integer("seed", *seed);
        if (color) args.text("color", *color);
        return self().call("particles", args.str());
    }

    Self& texture(std::optional<double> density = std::nullopt, std::optional<long long> seed = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (density) args.number("density", *density);
        if (seed) args.integer("seed", *seed);
        if (color) args.text("color", *color);
        return self().call("texture", args.str());
    }

    Self& focusMode() {
        detail::JsonArgs args;
        return self().call("focus_mode", args.str());
    }

    Self& hoverDimSlices() {
        detail::JsonArgs args;
        return self().call("hover_dim_slices", args.str());
    }

    Self& layerFocus() {
        detail::JsonArgs args;
        return self().call("layer_focus", args.str());
    }

    Self& plotlyFocus() {
        detail::JsonArgs args;
        return self().call("plotly_focus", args.str());
    }

    Self& sliceFocus() {
        detail::JsonArgs args;
        return self().call("slice_focus", args.str());
    }

    Self& sunburstFocus() {
        detail::JsonArgs args;
        return self().call("sunburst_focus", args.str());
    }

    Self& font(const std::string& name) {
        detail::JsonArgs args;
        args.text("name", name);
        return self().call("font", args.str());
    }

    Self& fontFamily(const std::string& name) {
        detail::JsonArgs args;
        args.text("name", name);
        return self().call("font_family", args.str());
    }

    Self& setFont(const std::string& name) {
        detail::JsonArgs args;
        args.text("name", name);
        return self().call("set_font", args.str());
    }

    Self& forecastLine(std::optional<long long> periods = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (periods) args.integer("periods", *periods);
        if (color) args.text("color", *color);
        return self().call("forecast_line", args.str());
    }

    Self& extrapolate(std::optional<long long> periods = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (periods) args.integer("periods", *periods);
        if (color) args.text("color", *color);
        return self().call("extrapolate", args.str());
    }

    Self& forecast(std::optional<long long> periods = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (periods) args.integer("periods", *periods);
        if (color) args.text("color", *color);
        return self().call("forecast", args.str());
    }

    Self& frames(const std::vector<std::vector<double>>& frames, std::optional<long long> speedMs = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt) {
        detail::JsonArgs args;
        args.list("frames", frames);
        if (speedMs) args.integer("speed_ms", *speedMs);
        if (labels) args.list("labels", *labels);
        return self().call("frames", args.str());
    }

    Self& animateFrames(const std::vector<std::vector<double>>& frames, std::optional<long long> speedMs = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt) {
        detail::JsonArgs args;
        args.list("frames", frames);
        if (speedMs) args.integer("speed_ms", *speedMs);
        if (labels) args.list("labels", *labels);
        return self().call("animate_frames", args.str());
    }

    Self& frameAnimation(const std::vector<std::vector<double>>& frames, std::optional<long long> speedMs = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt) {
        detail::JsonArgs args;
        args.list("frames", frames);
        if (speedMs) args.integer("speed_ms", *speedMs);
        if (labels) args.list("labels", *labels);
        return self().call("frame_animation", args.str());
    }

    Self& play(const std::vector<std::vector<double>>& frames, std::optional<long long> speedMs = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt) {
        detail::JsonArgs args;
        args.list("frames", frames);
        if (speedMs) args.integer("speed_ms", *speedMs);
        if (labels) args.list("labels", *labels);
        return self().call("play", args.str());
    }

    Self& sliderAnimation(const std::vector<std::vector<double>>& frames, std::optional<long long> speedMs = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt) {
        detail::JsonArgs args;
        args.list("frames", frames);
        if (speedMs) args.integer("speed_ms", *speedMs);
        if (labels) args.list("labels", *labels);
        return self().call("slider_animation", args.str());
    }

    Self& glow(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("glow", args.str());
    }

    Self& neon(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("neon", args.str());
    }

    Self& gradient(std::optional<std::string> colorscale = std::nullopt) {
        detail::JsonArgs args;
        if (colorscale) args.text("colorscale", *colorscale);
        return self().call("gradient", args.str());
    }

    Self& colorize(std::optional<std::string> colorscale = std::nullopt) {
        detail::JsonArgs args;
        if (colorscale) args.text("colorscale", *colorscale);
        return self().call("colorize", args.str());
    }

    Self& recolorByValue(std::optional<std::string> colorscale = std::nullopt) {
        detail::JsonArgs args;
        if (colorscale) args.text("colorscale", *colorscale);
        return self().call("recolor_by_value", args.str());
    }

    Self& valueGradient(std::optional<std::string> colorscale = std::nullopt) {
        detail::JsonArgs args;
        if (colorscale) args.text("colorscale", *colorscale);
        return self().call("value_gradient", args.str());
    }

    Self& gridAt(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("grid_at", args.str());
    }

    Self& baseline(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("baseline", args.str());
    }

    Self& refLine(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("ref_line", args.str());
    }

    Self& thresholdLine(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("threshold_line", args.str());
    }

    Self& valueLine(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("value_line", args.str());
    }

    Self& gridX() {
        detail::JsonArgs args;
        return self().call("grid_x", args.str());
    }

    Self& gridHorizontal() {
        detail::JsonArgs args;
        return self().call("grid_horizontal", args.str());
    }

    Self& xGrid() {
        detail::JsonArgs args;
        return self().call("x_grid", args.str());
    }

    Self& gridY() {
        detail::JsonArgs args;
        return self().call("grid_y", args.str());
    }

    Self& gridVertical() {
        detail::JsonArgs args;
        return self().call("grid_vertical", args.str());
    }

    Self& yGrid() {
        detail::JsonArgs args;
        return self().call("y_grid", args.str());
    }

    Self& gridlines(std::optional<bool> on = std::nullopt) {
        detail::JsonArgs args;
        if (on) args.boolean("on", *on);
        return self().call("gridlines", args.str());
    }

    Self& group(const std::string& name, std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        args.text("name", name);
        if (position) args.text("position", *position);
        return self().call("group", args.str());
    }

    Self& tabGroup(const std::string& name, std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        args.text("name", name);
        if (position) args.text("position", *position);
        return self().call("tab_group", args.str());
    }

    Self& groupHoverOpacity(std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        if (dim) args.number("dim", *dim);
        return self().call("group_hover_opacity", args.str());
    }

    Self& groupHover(std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        if (dim) args.number("dim", *dim);
        return self().call("group_hover", args.str());
    }

    Self& hoverDim(std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        if (dim) args.number("dim", *dim);
        return self().call("hover_dim", args.str());
    }

    Self& growthBadge(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("growth_badge", args.str());
    }

    Self& growth(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("growth", args.str());
    }

    Self& heatify(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("heatify", args.str());
    }

    Self& heatGauge(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("heat_gauge", args.str());
    }

    Self& valueHeatmap(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("value_heatmap", args.str());
    }

    Self& heightPx(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("height_px", args.str());
    }

    Self& height(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("height", args.str());
    }

    Self& hideGrid() {
        detail::JsonArgs args;
        return self().call("hide_grid", args.str());
    }

    Self& noGrid() {
        detail::JsonArgs args;
        return self().call("no_grid", args.str());
    }

    Self& highlight(long long index, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        if (color) args.text("color", *color);
        return self().call("highlight", args.str());
    }

    Self& mark(long long index, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        if (color) args.text("color", *color);
        return self().call("mark", args.str());
    }

    Self& spotlight(long long index, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        args.integer("index", index);
        if (color) args.text("color", *color);
        return self().call("spotlight", args.str());
    }

    Self& highlightGroup(const std::vector<std::string>& labels, std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        args.list("labels", labels);
        if (dim) args.number("dim", *dim);
        return self().call("highlight_group", args.str());
    }

    Self& focusGroup(const std::vector<std::string>& labels, std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        args.list("labels", labels);
        if (dim) args.number("dim", *dim);
        return self().call("focus_group", args.str());
    }

    Self& highlightLabels(const std::vector<std::string>& labels, std::optional<double> dim = std::nullopt) {
        detail::JsonArgs args;
        args.list("labels", labels);
        if (dim) args.number("dim", *dim);
        return self().call("highlight_labels", args.str());
    }

    Self& highlightRange(long long low, long long high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.integer("low", low);
        args.integer("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("highlight_range", args.str());
    }

    Self& hlRange(long long low, long long high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.integer("low", low);
        args.integer("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("hl_range", args.str());
    }

    Self& idxBand(long long low, long long high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.integer("low", low);
        args.integer("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("idx_band", args.str());
    }

    Self& hline(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("hline", args.str());
    }

    Self& hrule(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("hrule", args.str());
    }

    Self& targetLine(double value, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.number("value", value);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("target_line", args.str());
    }

    Self& horizontal() {
        detail::JsonArgs args;
        return self().call("horizontal", args.str());
    }

    Self& flipH() {
        detail::JsonArgs args;
        return self().call("flip_h", args.str());
    }

    Self& hbar() {
        detail::JsonArgs args;
        return self().call("hbar", args.str());
    }

    Self& hover(std::optional<bool> on = std::nullopt) {
        detail::JsonArgs args;
        if (on) args.boolean("on", *on);
        return self().call("hover", args.str());
    }

    Self& hoverFamily() {
        detail::JsonArgs args;
        return self().call("hover_family", args.str());
    }

    Self& familyHover() {
        detail::JsonArgs args;
        return self().call("family_hover", args.str());
    }

    Self& highlightFamily() {
        detail::JsonArgs args;
        return self().call("highlight_family", args.str());
    }

    Self& highlightLineage() {
        detail::JsonArgs args;
        return self().call("highlight_lineage", args.str());
    }

    Self& hoverGroup() {
        detail::JsonArgs args;
        return self().call("hover_group", args.str());
    }

    Self& hoverLineage() {
        detail::JsonArgs args;
        return self().call("hover_lineage", args.str());
    }

    Self& hoverSlots(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("hover_slots", args.str());
    }

    Self& hoverData(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("hover_data", args.str());
    }

    Self& hoverJson(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("hover_json", args.str());
    }

    Self& setHover(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("set_hover", args.str());
    }

    Self& tooltipSlots(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("tooltip_slots", args.str());
    }

    Self& withHover(const std::string& slotsJson) {
        detail::JsonArgs args;
        args.text("slots_json", slotsJson);
        return self().call("with_hover", args.str());
    }

    Self& hstack(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("hstack", args.str());
    }

    Self& columns(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("columns", args.str());
    }

    Self& sideBySide(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("side_by_side", args.str());
    }

    Self& twoCol(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("two_col", args.str());
    }

    Self& imageBg(const std::string& url, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("url", url);
        if (opacity) args.number("opacity", *opacity);
        return self().call("image_bg", args.str());
    }

    Self& backgroundImage(const std::string& url, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("url", url);
        if (opacity) args.number("opacity", *opacity);
        return self().call("background_image", args.str());
    }

    Self& bgImage(const std::string& url, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("url", url);
        if (opacity) args.number("opacity", *opacity);
        return self().call("bg_image", args.str());
    }

    Self& injectCss(const std::string& css) {
        detail::JsonArgs args;
        args.text("css", css);
        return self().call("inject_css", args.str());
    }

    Self& css(const std::string& css) {
        detail::JsonArgs args;
        args.text("css", css);
        return self().call("css", args.str());
    }

    Self& customCss(const std::string& css) {
        detail::JsonArgs args;
        args.text("css", css);
        return self().call("custom_css", args.str());
    }

    Self& injectJs(const std::string& js) {
        detail::JsonArgs args;
        args.text("js", js);
        return self().call("inject_js", args.str());
    }

    Self& customJs(const std::string& js) {
        detail::JsonArgs args;
        args.text("js", js);
        return self().call("custom_js", args.str());
    }

    Self& js(const std::string& js) {
        detail::JsonArgs args;
        args.text("js", js);
        return self().call("js", args.str());
    }

    Self& iqrBand(std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("iqr_band", args.str());
    }

    Self& iqr(std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("iqr", args.str());
    }

    Self& labelPosition(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("label_position", args.str());
    }

    Self& labelsAt(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("labels_at", args.str());
    }

    Self& lasso() {
        detail::JsonArgs args;
        return self().call("lasso", args.str());
    }

    Self& boxSelect() {
        detail::JsonArgs args;
        return self().call("box_select", args.str());
    }

    Self& rectSelect() {
        detail::JsonArgs args;
        return self().call("rect_select", args.str());
    }

    Self& rubberBand() {
        detail::JsonArgs args;
        return self().call("rubber_band", args.str());
    }

    Self& legend(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("legend", args.str());
    }

    Self& showLeg(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("show_leg", args.str());
    }

    Self& legendOffset(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("legend_offset", args.str());
    }

    Self& moveLegend(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("move_legend", args.str());
    }

    Self& shiftLegend(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("shift_legend", args.str());
    }

    Self& legendPosition(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("legend_position", args.str());
    }

    Self& legPos(std::optional<std::string> position = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        return self().call("leg_pos", args.str());
    }

    Self& logScale() {
        detail::JsonArgs args;
        return self().call("log_scale", args.str());
    }

    Self& logy() {
        detail::JsonArgs args;
        return self().call("logy", args.str());
    }

    Self& maskCircle(std::optional<double> cx = std::nullopt, std::optional<double> cy = std::nullopt, std::optional<double> r = std::nullopt) {
        detail::JsonArgs args;
        if (cx) args.number("cx", *cx);
        if (cy) args.number("cy", *cy);
        if (r) args.number("r", *r);
        return self().call("mask_circle", args.str());
    }

    Self& circleMask(std::optional<double> cx = std::nullopt, std::optional<double> cy = std::nullopt, std::optional<double> r = std::nullopt) {
        detail::JsonArgs args;
        if (cx) args.number("cx", *cx);
        if (cy) args.number("cy", *cy);
        if (r) args.number("r", *r);
        return self().call("circle_mask", args.str());
    }

    Self& clipCircle(std::optional<double> cx = std::nullopt, std::optional<double> cy = std::nullopt, std::optional<double> r = std::nullopt) {
        detail::JsonArgs args;
        if (cx) args.number("cx", *cx);
        if (cy) args.number("cy", *cy);
        if (r) args.number("r", *r);
        return self().call("clip_circle", args.str());
    }

    Self& roundMask(std::optional<double> cx = std::nullopt, std::optional<double> cy = std::nullopt, std::optional<double> r = std::nullopt) {
        detail::JsonArgs args;
        if (cx) args.number("cx", *cx);
        if (cy) args.number("cy", *cy);
        if (r) args.number("r", *r);
        return self().call("round_mask", args.str());
    }

    Self& maskPoly(std::optional<long long> sides = std::nullopt, std::optional<double> rotation = std::nullopt) {
        detail::JsonArgs args;
        if (sides) args.integer("sides", *sides);
        if (rotation) args.number("rotation", *rotation);
        return self().call("mask_poly", args.str());
    }

    Self& hexMask(std::optional<long long> sides = std::nullopt, std::optional<double> rotation = std::nullopt) {
        detail::JsonArgs args;
        if (sides) args.integer("sides", *sides);
        if (rotation) args.number("rotation", *rotation);
        return self().call("hex_mask", args.str());
    }

    Self& polygonMask(std::optional<long long> sides = std::nullopt, std::optional<double> rotation = std::nullopt) {
        detail::JsonArgs args;
        if (sides) args.integer("sides", *sides);
        if (rotation) args.number("rotation", *rotation);
        return self().call("polygon_mask", args.str());
    }

    Self& shapeMask(std::optional<long long> sides = std::nullopt, std::optional<double> rotation = std::nullopt) {
        detail::JsonArgs args;
        if (sides) args.integer("sides", *sides);
        if (rotation) args.number("rotation", *rotation);
        return self().call("shape_mask", args.str());
    }

    Self& mean(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("mean", args.str());
    }

    Self& avgLine(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("avg_line", args.str());
    }

    Self& meanLine(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("mean_line", args.str());
    }

    Self& median(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("median", args.str());
    }

    Self& medLine(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("med_line", args.str());
    }

    Self& medianLine(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("median_line", args.str());
    }

    Self& morphBg(std::optional<std::string> fromColor = std::nullopt, std::optional<std::string> toColor = std::nullopt, std::optional<double> duration = std::nullopt) {
        detail::JsonArgs args;
        if (fromColor) args.text("from_color", *fromColor);
        if (toColor) args.text("to_color", *toColor);
        if (duration) args.number("duration", *duration);
        return self().call("morph_bg", args.str());
    }

    Self& animatedBg(std::optional<std::string> fromColor = std::nullopt, std::optional<std::string> toColor = std::nullopt, std::optional<double> duration = std::nullopt) {
        detail::JsonArgs args;
        if (fromColor) args.text("from_color", *fromColor);
        if (toColor) args.text("to_color", *toColor);
        if (duration) args.number("duration", *duration);
        return self().call("animated_bg", args.str());
    }

    Self& gradientBg(std::optional<std::string> fromColor = std::nullopt, std::optional<std::string> toColor = std::nullopt, std::optional<double> duration = std::nullopt) {
        detail::JsonArgs args;
        if (fromColor) args.text("from_color", *fromColor);
        if (toColor) args.text("to_color", *toColor);
        if (duration) args.number("duration", *duration);
        return self().call("gradient_bg", args.str());
    }

    Self& morphGradient(std::optional<std::string> fromColor = std::nullopt, std::optional<std::string> toColor = std::nullopt, std::optional<double> duration = std::nullopt) {
        detail::JsonArgs args;
        if (fromColor) args.text("from_color", *fromColor);
        if (toColor) args.text("to_color", *toColor);
        if (duration) args.number("duration", *duration);
        return self().call("morph_gradient", args.str());
    }

    Self& movingAverage(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        return self().call("moving_average", args.str());
    }

    Self& rollingMean(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        return self().call("rolling_mean", args.str());
    }

    Self& neonBloom(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("neon_bloom", args.str());
    }

    Self& bloom(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("bloom", args.str());
    }

    Self& neonGlow(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("neon_glow", args.str());
    }

    Self& plasma(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("plasma", args.str());
    }

    Self& niceXAxis(std::optional<double> step = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        return self().call("nice_x_axis", args.str());
    }

    Self& formatXAxis(std::optional<double> step = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        return self().call("format_x_axis", args.str());
    }

    Self& roundXTicks(std::optional<double> step = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        return self().call("round_x_ticks", args.str());
    }

    Self& xTicksNice(std::optional<double> step = std::nullopt) {
        detail::JsonArgs args;
        if (step) args.number("step", *step);
        return self().call("x_ticks_nice", args.str());
    }

    Self& noAxes() {
        detail::JsonArgs args;
        return self().call("no_axes", args.str());
    }

    Self& dropAxes() {
        detail::JsonArgs args;
        return self().call("drop_axes", args.str());
    }

    Self& hideAxes() {
        detail::JsonArgs args;
        return self().call("hide_axes", args.str());
    }

    Self& hideAxis() {
        detail::JsonArgs args;
        return self().call("hide_axis", args.str());
    }

    Self& noAxis() {
        detail::JsonArgs args;
        return self().call("no_axis", args.str());
    }

    Self& removeAxes() {
        detail::JsonArgs args;
        return self().call("remove_axes", args.str());
    }

    Self& noBackground() {
        detail::JsonArgs args;
        return self().call("no_background", args.str());
    }

    Self& noBg() {
        detail::JsonArgs args;
        return self().call("no_bg", args.str());
    }

    Self& transparentBg() {
        detail::JsonArgs args;
        return self().call("transparent_bg", args.str());
    }

    Self& noHover() {
        detail::JsonArgs args;
        return self().call("no_hover", args.str());
    }

    Self& noTooltip() {
        detail::JsonArgs args;
        return self().call("no_tooltip", args.str());
    }

    Self& noLegend() {
        detail::JsonArgs args;
        return self().call("no_legend", args.str());
    }

    Self& hideLegend() {
        detail::JsonArgs args;
        return self().call("hide_legend", args.str());
    }

    Self& noRingGap() {
        detail::JsonArgs args;
        return self().call("no_ring_gap", args.str());
    }

    Self& disableRingGap() {
        detail::JsonArgs args;
        return self().call("disable_ring_gap", args.str());
    }

    Self& hideRingGap() {
        detail::JsonArgs args;
        return self().call("hide_ring_gap", args.str());
    }

    Self& noRingGapControl() {
        detail::JsonArgs args;
        return self().call("no_ring_gap_control", args.str());
    }

    Self& noSelect() {
        detail::JsonArgs args;
        return self().call("no_select", args.str());
    }

    Self& disableSelect() {
        detail::JsonArgs args;
        return self().call("disable_select", args.str());
    }

    Self& noTextSelect() {
        detail::JsonArgs args;
        return self().call("no_text_select", args.str());
    }

    Self& preventSelect() {
        detail::JsonArgs args;
        return self().call("prevent_select", args.str());
    }

    Self& unselectable() {
        detail::JsonArgs args;
        return self().call("unselectable", args.str());
    }

    Self& noTitle() {
        detail::JsonArgs args;
        return self().call("no_title", args.str());
    }

    Self& hideTitle() {
        detail::JsonArgs args;
        return self().call("hide_title", args.str());
    }

    Self& noValue() {
        detail::JsonArgs args;
        return self().call("no_value", args.str());
    }

    Self& hideValue() {
        detail::JsonArgs args;
        return self().call("hide_value", args.str());
    }

    Self& hideValues() {
        detail::JsonArgs args;
        return self().call("hide_values", args.str());
    }

    Self& noDataLabels() {
        detail::JsonArgs args;
        return self().call("no_data_labels", args.str());
    }

    Self& noValues() {
        detail::JsonArgs args;
        return self().call("no_values", args.str());
    }

    Self& noXAxis() {
        detail::JsonArgs args;
        return self().call("no_x_axis", args.str());
    }

    Self& dropX() {
        detail::JsonArgs args;
        return self().call("drop_x", args.str());
    }

    Self& hideX() {
        detail::JsonArgs args;
        return self().call("hide_x", args.str());
    }

    Self& hideXAxis() {
        detail::JsonArgs args;
        return self().call("hide_x_axis", args.str());
    }

    Self& noX() {
        detail::JsonArgs args;
        return self().call("no_x", args.str());
    }

    Self& removeX() {
        detail::JsonArgs args;
        return self().call("remove_x", args.str());
    }

    Self& noYAxis() {
        detail::JsonArgs args;
        return self().call("no_y_axis", args.str());
    }

    Self& dropY() {
        detail::JsonArgs args;
        return self().call("drop_y", args.str());
    }

    Self& hideY() {
        detail::JsonArgs args;
        return self().call("hide_y", args.str());
    }

    Self& hideYAxis() {
        detail::JsonArgs args;
        return self().call("hide_y_axis", args.str());
    }

    Self& noY() {
        detail::JsonArgs args;
        return self().call("no_y", args.str());
    }

    Self& removeY() {
        detail::JsonArgs args;
        return self().call("remove_y", args.str());
    }

    Self& orient3d(std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (mode) args.text("mode", *mode);
        return self().call("orient3d", args.str());
    }

    Self& orientation3d(std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (mode) args.text("mode", *mode);
        return self().call("orientation3d", args.str());
    }

    Self& rotate3d(std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (mode) args.text("mode", *mode);
        return self().call("rotate3d", args.str());
    }

    Self& tilt3d(std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (mode) args.text("mode", *mode);
        return self().call("tilt3d", args.str());
    }

    Self& outliers(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("outliers", args.str());
    }

    Self& anomalies(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("anomalies", args.str());
    }

    Self& flagOutliers(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("flag_outliers", args.str());
    }

    Self& scatterOutliers(std::optional<double> thresholdStd = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdStd) args.number("threshold_std", *thresholdStd);
        if (color) args.text("color", *color);
        return self().call("scatter_outliers", args.str());
    }

    Self& outline(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("outline", args.str());
    }

    Self& border(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("border", args.str());
    }

    Self& stroke(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("stroke", args.str());
    }

    Self& palette(const std::vector<long long>& colors) {
        detail::JsonArgs args;
        args.list("colors", colors);
        return self().call("palette", args.str());
    }

    Self& paretoMarker(std::optional<double> thresholdPct = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdPct) args.number("threshold_pct", *thresholdPct);
        if (color) args.text("color", *color);
        return self().call("pareto_marker", args.str());
    }

    Self& eightyTwenty(std::optional<double> thresholdPct = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdPct) args.number("threshold_pct", *thresholdPct);
        if (color) args.text("color", *color);
        return self().call("eighty_twenty", args.str());
    }

    Self& pareto(std::optional<double> thresholdPct = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (thresholdPct) args.number("threshold_pct", *thresholdPct);
        if (color) args.text("color", *color);
        return self().call("pareto", args.str());
    }

    Self& patternOverlay(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("pattern_overlay", args.str());
    }

    Self& fillPattern(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("fill_pattern", args.str());
    }

    Self& hatch(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("hatch", args.str());
    }

    Self& hatching(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("hatching", args.str());
    }

    Self& patternFill(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("pattern_fill", args.str());
    }

    Self& shapeTexture(std::optional<std::string> pattern = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (pattern) args.text("pattern", *pattern);
        if (opacity) args.number("opacity", *opacity);
        return self().call("shape_texture", args.str());
    }

    Self& pctOfTotal(std::optional<long long> decimals = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (decimals) args.integer("decimals", *decimals);
        if (color) args.text("color", *color);
        return self().call("pct_of_total", args.str());
    }

    Self& pct(std::optional<long long> decimals = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (decimals) args.integer("decimals", *decimals);
        if (color) args.text("color", *color);
        return self().call("pct", args.str());
    }

    Self& percentileBand(double lowPct, double highPct, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("low_pct", lowPct);
        args.number("high_pct", highPct);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("percentile_band", args.str());
    }

    Self& pctBand(double lowPct, double highPct, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("low_pct", lowPct);
        args.number("high_pct", highPct);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("pct_band", args.str());
    }

    Self& pick() {
        detail::JsonArgs args;
        return self().call("pick", args.str());
    }

    Self& elementCompare() {
        detail::JsonArgs args;
        return self().call("element_compare", args.str());
    }

    Self& selectCompare() {
        detail::JsonArgs args;
        return self().call("select_compare", args.str());
    }

    Self& pngButton() {
        detail::JsonArgs args;
        return self().call("png_button", args.str());
    }

    Self& downloadPng() {
        detail::JsonArgs args;
        return self().call("download_png", args.str());
    }

    Self& exportPngButton() {
        detail::JsonArgs args;
        return self().call("export_png_button", args.str());
    }

    Self& pngDownload() {
        detail::JsonArgs args;
        return self().call("png_download", args.str());
    }

    Self& pulse(std::optional<double> duration = std::nullopt, std::optional<std::vector<long long>> index = std::nullopt, std::optional<double> above = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (duration) args.number("duration", *duration);
        if (index) args.list("index", *index);
        if (above) args.number("above", *above);
        if (color) args.text("color", *color);
        return self().call("pulse", args.str());
    }

    Self& beacon(std::optional<double> duration = std::nullopt, std::optional<std::vector<long long>> index = std::nullopt, std::optional<double> above = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (duration) args.number("duration", *duration);
        if (index) args.list("index", *index);
        if (above) args.number("above", *above);
        if (color) args.text("color", *color);
        return self().call("beacon", args.str());
    }

    Self& blink(std::optional<double> duration = std::nullopt, std::optional<std::vector<long long>> index = std::nullopt, std::optional<double> above = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (duration) args.number("duration", *duration);
        if (index) args.list("index", *index);
        if (above) args.number("above", *above);
        if (color) args.text("color", *color);
        return self().call("blink", args.str());
    }

    Self& rangeButtons() {
        detail::JsonArgs args;
        return self().call("range_buttons", args.str());
    }

    Self& dateButtons() {
        detail::JsonArgs args;
        return self().call("date_buttons", args.str());
    }

    Self& quickRange() {
        detail::JsonArgs args;
        return self().call("quick_range", args.str());
    }

    Self& rangeSelector() {
        detail::JsonArgs args;
        return self().call("range_selector", args.str());
    }

    Self& timeRangeButtons() {
        detail::JsonArgs args;
        return self().call("time_range_buttons", args.str());
    }

    Self& rangeSlider() {
        detail::JsonArgs args;
        return self().call("range_slider", args.str());
    }

    Self& dateRange() {
        detail::JsonArgs args;
        return self().call("date_range", args.str());
    }

    Self& filterRange() {
        detail::JsonArgs args;
        return self().call("filter_range", args.str());
    }

    Self& slider() {
        detail::JsonArgs args;
        return self().call("slider", args.str());
    }

    Self& timeSlider() {
        detail::JsonArgs args;
        return self().call("time_slider", args.str());
    }

    Self& rankBadges(std::optional<long long> topN = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (topN) args.integer("top_n", *topN);
        if (color) args.text("color", *color);
        return self().call("rank_badges", args.str());
    }

    Self& ranks(std::optional<long long> topN = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (topN) args.integer("top_n", *topN);
        if (color) args.text("color", *color);
        return self().call("ranks", args.str());
    }

    Self& rankLabels(std::optional<bool> ascending = std::nullopt) {
        detail::JsonArgs args;
        if (ascending) args.boolean("ascending", *ascending);
        return self().call("rank_labels", args.str());
    }

    Self& fullRanks(std::optional<bool> ascending = std::nullopt) {
        detail::JsonArgs args;
        if (ascending) args.boolean("ascending", *ascending);
        return self().call("full_ranks", args.str());
    }

    Self& rankAll(std::optional<bool> ascending = std::nullopt) {
        detail::JsonArgs args;
        if (ascending) args.boolean("ascending", *ascending);
        return self().call("rank_all", args.str());
    }

    Self& referenceBand(double low, double high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("low", low);
        args.number("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("reference_band", args.str());
    }

    Self& refBand(double low, double high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("low", low);
        args.number("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("ref_band", args.str());
    }

    Self& targetZone(double low, double high, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.number("low", low);
        args.number("high", high);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("target_zone", args.str());
    }

    Self& responsive() {
        detail::JsonArgs args;
        return self().call("responsive", args.str());
    }

    Self& autoSize() {
        detail::JsonArgs args;
        return self().call("auto_size", args.str());
    }

    Self& fluid() {
        detail::JsonArgs args;
        return self().call("fluid", args.str());
    }

    Self& rollingMedian(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        return self().call("rolling_median", args.str());
    }

    Self& medianTrend(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        return self().call("median_trend", args.str());
    }

    Self& robustAverage(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        return self().call("robust_average", args.str());
    }

    Self& rollingStdBand(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("rolling_std_band", args.str());
    }

    Self& bollingerBand(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("bollinger_band", args.str());
    }

    Self& volatilityBand(std::optional<long long> window = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (window) args.integer("window", *window);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("volatility_band", args.str());
    }

    Self& rotate(std::optional<long long> deg = std::nullopt) {
        detail::JsonArgs args;
        if (deg) args.integer("deg", *deg);
        return self().call("rotate", args.str());
    }

    Self& spin(std::optional<long long> deg = std::nullopt) {
        detail::JsonArgs args;
        if (deg) args.integer("deg", *deg);
        return self().call("spin", args.str());
    }

    Self& rotateLabels(long long angle) {
        detail::JsonArgs args;
        args.integer("angle", angle);
        return self().call("rotate_labels", args.str());
    }

    Self& tiltLabels(long long angle) {
        detail::JsonArgs args;
        args.integer("angle", angle);
        return self().call("tilt_labels", args.str());
    }

    Self& scale(double factor) {
        detail::JsonArgs args;
        args.number("factor", factor);
        return self().call("scale", args.str());
    }

    Self& resize(double factor) {
        detail::JsonArgs args;
        args.number("factor", factor);
        return self().call("resize", args.str());
    }

    Self& scatterRegression(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("scatter_regression", args.str());
    }

    Self& lmplot(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("lmplot", args.str());
    }

    Self& regressionLine(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("regression_line", args.str());
    }

    Self& secondaryY(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("secondary_y", args.str());
    }

    Self& dualAxis(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("dual_axis", args.str());
    }

    Self& rightAxis(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("right_axis", args.str());
    }

    Self& secondAxis(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("second_axis", args.str());
    }

    Self& twinAxis(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("twin_axis", args.str());
    }

    Self& y2(const std::vector<double>& values, std::optional<std::string> color = std::nullopt, std::optional<std::string> label = std::nullopt) {
        detail::JsonArgs args;
        args.list("values", values);
        if (color) args.text("color", *color);
        if (label) args.text("label", *label);
        return self().call("y2", args.str());
    }

    Self& segmentBars() {
        detail::JsonArgs args;
        return self().call("segment_bars", args.str());
    }

    Self& setBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("set_bg", args.str());
    }

    Self& background(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("background", args.str());
    }

    Self& bg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("bg", args.str());
    }

    Self& setFontSize(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("set_font_size", args.str());
    }

    Self& fontSize(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("font_size", args.str());
    }

    Self& setFrame(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("set_frame", args.str());
    }

    Self& frame(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("frame", args.str());
    }

    Self& setMargin(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("set_margin", args.str());
    }

    Self& margin(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("margin", args.str());
    }

    Self& setOpacity(double value) {
        detail::JsonArgs args;
        args.number("value", value);
        return self().call("set_opacity", args.str());
    }

    Self& alpha(double value) {
        detail::JsonArgs args;
        args.number("value", value);
        return self().call("alpha", args.str());
    }

    Self& opacity(double value) {
        detail::JsonArgs args;
        args.number("value", value);
        return self().call("opacity", args.str());
    }

    Self& setPadding(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("set_padding", args.str());
    }

    Self& padding(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("padding", args.str());
    }

    Self& shadow(std::optional<long long> blur = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (blur) args.integer("blur", *blur);
        if (color) args.text("color", *color);
        return self().call("shadow", args.str());
    }

    Self& dropShadow(std::optional<long long> blur = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (blur) args.integer("blur", *blur);
        if (color) args.text("color", *color);
        return self().call("drop_shadow", args.str());
    }

    Self& showGrid() {
        detail::JsonArgs args;
        return self().call("show_grid", args.str());
    }

    Self& grid() {
        detail::JsonArgs args;
        return self().call("grid", args.str());
    }

    Self& showLabels(std::optional<std::string> position = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt, std::optional<std::vector<std::string>> colors = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        if (labels) args.list("labels", *labels);
        if (colors) args.list("colors", *colors);
        return self().call("show_labels", args.str());
    }

    Self& labels(std::optional<std::string> position = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt, std::optional<std::vector<std::string>> colors = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        if (labels) args.list("labels", *labels);
        if (colors) args.list("colors", *colors);
        return self().call("labels", args.str());
    }

    Self& legendLabels(std::optional<std::string> position = std::nullopt, std::optional<std::vector<std::string>> labels = std::nullopt, std::optional<std::vector<std::string>> colors = std::nullopt) {
        detail::JsonArgs args;
        if (position) args.text("position", *position);
        if (labels) args.list("labels", *labels);
        if (colors) args.list("colors", *colors);
        return self().call("legend_labels", args.str());
    }

    Self& showLegend() {
        detail::JsonArgs args;
        return self().call("show_legend", args.str());
    }

    Self& leg() {
        detail::JsonArgs args;
        return self().call("leg", args.str());
    }

    Self& showTitle() {
        detail::JsonArgs args;
        return self().call("show_title", args.str());
    }

    Self& titleOn() {
        detail::JsonArgs args;
        return self().call("title_on", args.str());
    }

    Self& sigmaBands(std::optional<double> n = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.number("n", *n);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("sigma_bands", args.str());
    }

    Self& controlBand(std::optional<double> n = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.number("n", *n);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("control_band", args.str());
    }

    Self& processBand(std::optional<double> n = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.number("n", *n);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("process_band", args.str());
    }

    Self& stdEnvelope(std::optional<double> n = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        if (n) args.number("n", *n);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("std_envelope", args.str());
    }

    Self& size(std::optional<long long> width = std::nullopt, std::optional<long long> height = std::nullopt) {
        detail::JsonArgs args;
        if (width) args.integer("width", *width);
        if (height) args.integer("height", *height);
        return self().call("size", args.str());
    }

    Self& sortBy(std::optional<std::string> order = std::nullopt) {
        detail::JsonArgs args;
        if (order) args.text("order", *order);
        return self().call("sort_by", args.str());
    }

    Self& orderBy(std::optional<std::string> order = std::nullopt) {
        detail::JsonArgs args;
        if (order) args.text("order", *order);
        return self().call("order_by", args.str());
    }

    Self& sort(std::optional<std::string> order = std::nullopt) {
        detail::JsonArgs args;
        if (order) args.text("order", *order);
        return self().call("sort", args.str());
    }

    Self& sortOrder(std::optional<std::string> order = std::nullopt) {
        detail::JsonArgs args;
        if (order) args.text("order", *order);
        return self().call("sort_order", args.str());
    }

    Self& sparseGrid() {
        detail::JsonArgs args;
        return self().call("sparse_grid", args.str());
    }

    Self& dashedGrid() {
        detail::JsonArgs args;
        return self().call("dashed_grid", args.str());
    }

    Self& dottedGrid() {
        detail::JsonArgs args;
        return self().call("dotted_grid", args.str());
    }

    Self& stamp(const std::string& text, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> size = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (size) args.number("size", *size);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("stamp", args.str());
    }

    Self& bigText(const std::string& text, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> size = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (size) args.number("size", *size);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("big_text", args.str());
    }

    Self& labelStamp(const std::string& text, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> size = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (size) args.number("size", *size);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("label_stamp", args.str());
    }

    Self& watermarkText(const std::string& text, std::optional<double> x = std::nullopt, std::optional<double> y = std::nullopt, std::optional<double> size = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (x) args.number("x", *x);
        if (y) args.number("y", *y);
        if (size) args.number("size", *size);
        if (color) args.text("color", *color);
        if (opacity) args.number("opacity", *opacity);
        return self().call("watermark_text", args.str());
    }

    Self& statsBadge(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("stats_badge", args.str());
    }

    Self& describeBadge(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("describe_badge", args.str());
    }

    Self& kpiStats(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("kpi_stats", args.str());
    }

    Self& statsPanel(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("stats_panel", args.str());
    }

    Self& summaryBadge(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("summary_badge", args.str());
    }

    Self& subtitle(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("subtitle", args.str());
    }

    Self& sub(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("sub", args.str());
    }

    Self& textAngle(long long degrees) {
        detail::JsonArgs args;
        args.integer("degrees", degrees);
        return self().call("text_angle", args.str());
    }

    Self& rotateText(long long degrees) {
        detail::JsonArgs args;
        args.integer("degrees", degrees);
        return self().call("rotate_text", args.str());
    }

    Self& textAuto(std::optional<std::string> format = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<long long> angle = std::nullopt, std::optional<long long> fontSize = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (format) args.text("format", *format);
        if (position) args.text("position", *position);
        if (angle) args.integer("angle", *angle);
        if (fontSize) args.integer("font_size", *fontSize);
        if (color) args.text("color", *color);
        return self().call("text_auto", args.str());
    }

    Self& autoText(std::optional<std::string> format = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<long long> angle = std::nullopt, std::optional<long long> fontSize = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (format) args.text("format", *format);
        if (position) args.text("position", *position);
        if (angle) args.integer("angle", *angle);
        if (fontSize) args.integer("font_size", *fontSize);
        if (color) args.text("color", *color);
        return self().call("auto_text", args.str());
    }

    Self& dataLabels(std::optional<std::string> format = std::nullopt, std::optional<std::string> position = std::nullopt, std::optional<long long> angle = std::nullopt, std::optional<long long> fontSize = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (format) args.text("format", *format);
        if (position) args.text("position", *position);
        if (angle) args.integer("angle", *angle);
        if (fontSize) args.integer("font_size", *fontSize);
        if (color) args.text("color", *color);
        return self().call("data_labels", args.str());
    }

    Self& textFont(std::optional<std::string> family = std::nullopt, std::optional<long long> size = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (family) args.text("family", *family);
        if (size) args.integer("size", *size);
        if (color) args.text("color", *color);
        return self().call("text_font", args.str());
    }

    Self& fontText(std::optional<std::string> family = std::nullopt, std::optional<long long> size = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (family) args.text("family", *family);
        if (size) args.integer("size", *size);
        if (color) args.text("color", *color);
        return self().call("font_text", args.str());
    }

    Self& textPosition(const std::string& position) {
        detail::JsonArgs args;
        args.text("position", position);
        return self().call("text_position", args.str());
    }

    Self& textPos(const std::string& position) {
        detail::JsonArgs args;
        args.text("position", position);
        return self().call("text_pos", args.str());
    }

    Self& thresholdCrossings(double threshold, std::optional<std::string> upColor = std::nullopt, std::optional<std::string> downColor = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (upColor) args.text("up_color", *upColor);
        if (downColor) args.text("down_color", *downColor);
        return self().call("threshold_crossings", args.str());
    }

    Self& crossPoints(double threshold, std::optional<std::string> upColor = std::nullopt, std::optional<std::string> downColor = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (upColor) args.text("up_color", *upColor);
        if (downColor) args.text("down_color", *downColor);
        return self().call("cross_points", args.str());
    }

    Self& crossingMarkers(double threshold, std::optional<std::string> upColor = std::nullopt, std::optional<std::string> downColor = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (upColor) args.text("up_color", *upColor);
        if (downColor) args.text("down_color", *downColor);
        return self().call("crossing_markers", args.str());
    }

    Self& thresholdMarkers(double threshold, std::optional<std::string> upColor = std::nullopt, std::optional<std::string> downColor = std::nullopt) {
        detail::JsonArgs args;
        args.number("threshold", threshold);
        if (upColor) args.text("up_color", *upColor);
        if (downColor) args.text("down_color", *downColor);
        return self().call("threshold_markers", args.str());
    }

    Self& title(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("title", args.str());
    }

    Self& titleColor(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("title_color", args.str());
    }

    Self& tc(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("tc", args.str());
    }

    Self& ttlColor(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("ttl_color", args.str());
    }

    Self& titleOffset(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("title_offset", args.str());
    }

    Self& moveTitle(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("move_title", args.str());
    }

    Self& shiftTitle(std::optional<long long> dx = std::nullopt, std::optional<long long> dy = std::nullopt) {
        detail::JsonArgs args;
        if (dx) args.integer("dx", *dx);
        if (dy) args.integer("dy", *dy);
        return self().call("shift_title", args.str());
    }

    Self& titleSize(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("title_size", args.str());
    }

    Self& ttlSize(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("ttl_size", args.str());
    }

    Self& trace(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("trace", args.str());
    }

    Self& addLine(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("add_line", args.str());
    }

    Self& annotateLine(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("annotate_line", args.str());
    }

    Self& draw(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("draw", args.str());
    }

    Self& drawLine(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("draw_line", args.str());
    }

    Self& guideline(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("guideline", args.str());
    }

    Self& line(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("line", args.str());
    }

    Self& markerLine(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("marker_line", args.str());
    }

    Self& overlayLine(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("overlay_line", args.str());
    }

    Self& rule(std::optional<double> x1 = std::nullopt, std::optional<double> y1 = std::nullopt, std::optional<double> x2 = std::nullopt, std::optional<double> y2 = std::nullopt, std::optional<std::string> color = std::nullopt, std::optional<std::string> dash = std::nullopt, std::optional<double> width = std::nullopt, std::optional<bool> vertical = std::nullopt, std::optional<std::vector<double>> values = std::nullopt) {
        detail::JsonArgs args;
        if (x1) args.number("x1", *x1);
        if (y1) args.number("y1", *y1);
        if (x2) args.number("x2", *x2);
        if (y2) args.number("y2", *y2);
        if (color) args.text("color", *color);
        if (dash) args.text("dash", *dash);
        if (width) args.number("width", *width);
        if (vertical) args.boolean("vertical", *vertical);
        if (values) args.list("values", *values);
        return self().call("rule", args.str());
    }

    Self& trendline(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("trendline", args.str());
    }

    Self& regline(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("regline", args.str());
    }

    Self& trend(std::optional<std::string> color = std::nullopt, std::optional<double> width = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        if (width) args.number("width", *width);
        return self().call("trend", args.str());
    }

    Self& turningPoints(std::optional<std::string> peakColor = std::nullopt, std::optional<std::string> troughColor = std::nullopt) {
        detail::JsonArgs args;
        if (peakColor) args.text("peak_color", *peakColor);
        if (troughColor) args.text("trough_color", *troughColor);
        return self().call("turning_points", args.str());
    }

    Self& localExtrema(std::optional<std::string> peakColor = std::nullopt, std::optional<std::string> troughColor = std::nullopt) {
        detail::JsonArgs args;
        if (peakColor) args.text("peak_color", *peakColor);
        if (troughColor) args.text("trough_color", *troughColor);
        return self().call("local_extrema", args.str());
    }

    Self& peakFinder(std::optional<std::string> peakColor = std::nullopt, std::optional<std::string> troughColor = std::nullopt) {
        detail::JsonArgs args;
        if (peakColor) args.text("peak_color", *peakColor);
        if (troughColor) args.text("trough_color", *troughColor);
        return self().call("peak_finder", args.str());
    }

    Self& peaksTroughs(std::optional<std::string> peakColor = std::nullopt, std::optional<std::string> troughColor = std::nullopt) {
        detail::JsonArgs args;
        if (peakColor) args.text("peak_color", *peakColor);
        if (troughColor) args.text("trough_color", *troughColor);
        return self().call("peaks_troughs", args.str());
    }

    Self& swingPoints(std::optional<std::string> peakColor = std::nullopt, std::optional<std::string> troughColor = std::nullopt) {
        detail::JsonArgs args;
        if (peakColor) args.text("peak_color", *peakColor);
        if (troughColor) args.text("trough_color", *troughColor);
        return self().call("swing_points", args.str());
    }

    Self& uniformText(std::optional<long long> minSize = std::nullopt, std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (minSize) args.integer("min_size", *minSize);
        if (mode) args.text("mode", *mode);
        return self().call("uniform_text", args.str());
    }

    Self& uniform(std::optional<long long> minSize = std::nullopt, std::optional<std::string> mode = std::nullopt) {
        detail::JsonArgs args;
        if (minSize) args.integer("min_size", *minSize);
        if (mode) args.text("mode", *mode);
        return self().call("uniform", args.str());
    }

    Self& valueLabels(std::optional<long long> decimals = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (decimals) args.integer("decimals", *decimals);
        if (color) args.text("color", *color);
        return self().call("value_labels", args.str());
    }

    Self& barLabels(std::optional<long long> decimals = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (decimals) args.integer("decimals", *decimals);
        if (color) args.text("color", *color);
        return self().call("bar_labels", args.str());
    }

    Self& vlabels(std::optional<long long> decimals = std::nullopt, std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (decimals) args.integer("decimals", *decimals);
        if (color) args.text("color", *color);
        return self().call("vlabels", args.str());
    }

    Self& voidBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("void_bg", args.str());
    }

    Self& cosmosBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("cosmos_bg", args.str());
    }

    Self& darkBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("dark_bg", args.str());
    }

    Self& nightBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("night_bg", args.str());
    }

    Self& spaceBg(std::optional<std::string> color = std::nullopt) {
        detail::JsonArgs args;
        if (color) args.text("color", *color);
        return self().call("space_bg", args.str());
    }

    Self& vstack(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("vstack", args.str());
    }

    Self& rows(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("rows", args.str());
    }

    Self& stack(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("stack", args.str());
    }

    Self& twoRow(Self& other, std::optional<long long> gap = std::nullopt) {
        detail::JsonArgs args;
        args.chart("other", other);
        if (gap) args.integer("gap", *gap);
        return self().call("two_row", args.str());
    }

    Self& watermark(const std::string& text, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (opacity) args.number("opacity", *opacity);
        return self().call("watermark", args.str());
    }

    Self& wm(const std::string& text, std::optional<double> opacity = std::nullopt) {
        detail::JsonArgs args;
        args.text("text", text);
        if (opacity) args.number("opacity", *opacity);
        return self().call("wm", args.str());
    }

    Self& widthPx(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("width_px", args.str());
    }

    Self& width(long long px) {
        detail::JsonArgs args;
        args.integer("px", px);
        return self().call("width", args.str());
    }

    Self& xLabel(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("x_label", args.str());
    }

    Self& xLabelsRotation(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("x_labels_rotation", args.str());
    }

    Self& rotateXLabels(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("rotate_x_labels", args.str());
    }

    Self& tiltX(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("tilt_x", args.str());
    }

    Self& xLabelAngle(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("x_label_angle", args.str());
    }

    Self& yLabel(const std::string& text) {
        detail::JsonArgs args;
        args.text("text", text);
        return self().call("y_label", args.str());
    }

    Self& yLabelsRotation(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("y_labels_rotation", args.str());
    }

    Self& rotateYLabels(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("rotate_y_labels", args.str());
    }

    Self& tiltY(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("tilt_y", args.str());
    }

    Self& yLabelAngle(std::optional<long long> degrees = std::nullopt) {
        detail::JsonArgs args;
        if (degrees) args.integer("degrees", *degrees);
        return self().call("y_label_angle", args.str());
    }

    Self& zoom() {
        detail::JsonArgs args;
        return self().call("zoom", args.str());
    }

    Self& magnify() {
        detail::JsonArgs args;
        return self().call("magnify", args.str());
    }

    Self& zscoreHeat() {
        detail::JsonArgs args;
        return self().call("zscore_heat", args.str());
    }

    Self& heatbars() {
        detail::JsonArgs args;
        return self().call("heatbars", args.str());
    }

    Self& zheat() {
        detail::JsonArgs args;
        return self().call("zheat", args.str());
    }

private:
    Self& self() { return static_cast<Self&>(*this); }
};

}

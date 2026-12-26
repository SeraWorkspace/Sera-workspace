#nullable enable
using System.Text.Json;
using System.Text.Json.Nodes;

namespace SeraPlot
{
    public sealed partial class Chart
    {
        private static void Put<T>(JsonObject args, string key, T value)
        {
            if (value is null) return;
            args[key] = JsonSerializer.SerializeToNode(value);
        }

        private Chart Apply(string name, JsonObject args) => Call(name, args.ToJsonString());

        public Chart A11y(string? title = null, string? desc = null)
        {
            var args = new JsonObject();
            Put(args, "title", title);
            Put(args, "desc", desc);
            return Apply("a11y", args);
        }

        public Chart Accessibility(string? title = null, string? desc = null)
        {
            var args = new JsonObject();
            Put(args, "title", title);
            Put(args, "desc", desc);
            return Apply("accessibility", args);
        }

        public Chart Aria(string? title = null, string? desc = null)
        {
            var args = new JsonObject();
            Put(args, "title", title);
            Put(args, "desc", desc);
            return Apply("aria", args);
        }

        public Chart AddMedia(string kind, string src, double? x = null, double? y = null, double? width = null, double? height = null, string? shape = null, double? opacity = null, string? anchor = null, string? position = null, double? dx = null, double? dy = null, bool? draggable = null)
        {
            var args = new JsonObject();
            Put(args, "kind", kind);
            Put(args, "src", src);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "width", width);
            Put(args, "height", height);
            Put(args, "shape", shape);
            Put(args, "opacity", opacity);
            Put(args, "anchor", anchor);
            Put(args, "position", position);
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            Put(args, "draggable", draggable);
            return Apply("add_media", args);
        }

        public Chart AddImage(string kind, string src, double? x = null, double? y = null, double? width = null, double? height = null, string? shape = null, double? opacity = null, string? anchor = null, string? position = null, double? dx = null, double? dy = null, bool? draggable = null)
        {
            var args = new JsonObject();
            Put(args, "kind", kind);
            Put(args, "src", src);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "width", width);
            Put(args, "height", height);
            Put(args, "shape", shape);
            Put(args, "opacity", opacity);
            Put(args, "anchor", anchor);
            Put(args, "position", position);
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            Put(args, "draggable", draggable);
            return Apply("add_image", args);
        }

        public Chart AttachMedia(string kind, string src, double? x = null, double? y = null, double? width = null, double? height = null, string? shape = null, double? opacity = null, string? anchor = null, string? position = null, double? dx = null, double? dy = null, bool? draggable = null)
        {
            var args = new JsonObject();
            Put(args, "kind", kind);
            Put(args, "src", src);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "width", width);
            Put(args, "height", height);
            Put(args, "shape", shape);
            Put(args, "opacity", opacity);
            Put(args, "anchor", anchor);
            Put(args, "position", position);
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            Put(args, "draggable", draggable);
            return Apply("attach_media", args);
        }

        public Chart Media(string kind, string src, double? x = null, double? y = null, double? width = null, double? height = null, string? shape = null, double? opacity = null, string? anchor = null, string? position = null, double? dx = null, double? dy = null, bool? draggable = null)
        {
            var args = new JsonObject();
            Put(args, "kind", kind);
            Put(args, "src", src);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "width", width);
            Put(args, "height", height);
            Put(args, "shape", shape);
            Put(args, "opacity", opacity);
            Put(args, "anchor", anchor);
            Put(args, "position", position);
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            Put(args, "draggable", draggable);
            return Apply("media", args);
        }

        public Chart OverlayMedia(string kind, string src, double? x = null, double? y = null, double? width = null, double? height = null, string? shape = null, double? opacity = null, string? anchor = null, string? position = null, double? dx = null, double? dy = null, bool? draggable = null)
        {
            var args = new JsonObject();
            Put(args, "kind", kind);
            Put(args, "src", src);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "width", width);
            Put(args, "height", height);
            Put(args, "shape", shape);
            Put(args, "opacity", opacity);
            Put(args, "anchor", anchor);
            Put(args, "position", position);
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            Put(args, "draggable", draggable);
            return Apply("overlay_media", args);
        }

        public Chart Animate(long? duration = null)
        {
            var args = new JsonObject();
            Put(args, "duration", duration);
            return Apply("animate", args);
        }

        public Chart Animation(long? duration = null)
        {
            var args = new JsonObject();
            Put(args, "duration", duration);
            return Apply("animation", args);
        }

        public Chart AnnotateGap(long idx1, long idx2, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "idx1", idx1);
            Put(args, "idx2", idx2);
            Put(args, "color", color);
            return Apply("annotate_gap", args);
        }

        public Chart BracketDiff(long idx1, long idx2, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "idx1", idx1);
            Put(args, "idx2", idx2);
            Put(args, "color", color);
            return Apply("bracket_diff", args);
        }

        public Chart CompareBars(long idx1, long idx2, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "idx1", idx1);
            Put(args, "idx2", idx2);
            Put(args, "color", color);
            return Apply("compare_bars", args);
        }

        public Chart DeltaBracket(long idx1, long idx2, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "idx1", idx1);
            Put(args, "idx2", idx2);
            Put(args, "color", color);
            return Apply("delta_bracket", args);
        }

        public Chart GapAnnotation(long idx1, long idx2, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "idx1", idx1);
            Put(args, "idx2", idx2);
            Put(args, "color", color);
            return Apply("gap_annotation", args);
        }

        public Chart AnnotateMax(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("annotate_max", args);
        }

        public Chart AnnMax(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("ann_max", args);
        }

        public Chart MarkMax(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("mark_max", args);
        }

        public Chart AnnotateMin(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("annotate_min", args);
        }

        public Chart AnnMin(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("ann_min", args);
        }

        public Chart MarkMin(string? label = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "label", label);
            Put(args, "color", color);
            return Apply("mark_min", args);
        }

        public Chart ApplyColorBindings()
        {
            var args = new JsonObject();
            return Apply("apply_color_bindings", args);
        }

        public Chart ApplyBindings()
        {
            var args = new JsonObject();
            return Apply("apply_bindings", args);
        }

        public Chart ColorFromBindings()
        {
            var args = new JsonObject();
            return Apply("color_from_bindings", args);
        }

        public Chart AxisLabelAngle(long? xAngle = null, long? yAngle = null)
        {
            var args = new JsonObject();
            Put(args, "x_angle", xAngle);
            Put(args, "y_angle", yAngle);
            return Apply("axis_label_angle", args);
        }

        public Chart LabelAngle(long? xAngle = null, long? yAngle = null)
        {
            var args = new JsonObject();
            Put(args, "x_angle", xAngle);
            Put(args, "y_angle", yAngle);
            return Apply("label_angle", args);
        }

        public Chart TickAngle(long? xAngle = null, long? yAngle = null)
        {
            var args = new JsonObject();
            Put(args, "x_angle", xAngle);
            Put(args, "y_angle", yAngle);
            return Apply("tick_angle", args);
        }

        public Chart BarGap(double? ratio = null)
        {
            var args = new JsonObject();
            Put(args, "ratio", ratio);
            return Apply("bar_gap", args);
        }

        public Chart Gap(double? ratio = null)
        {
            var args = new JsonObject();
            Put(args, "ratio", ratio);
            return Apply("gap", args);
        }

        public Chart BarScale(double[] factors)
        {
            var args = new JsonObject();
            Put(args, "factors", factors);
            return Apply("bar_scale", args);
        }

        public Chart BarHeights(double[] factors)
        {
            var args = new JsonObject();
            Put(args, "factors", factors);
            return Apply("bar_heights", args);
        }

        public Chart ScaleBars(double[] factors)
        {
            var args = new JsonObject();
            Put(args, "factors", factors);
            return Apply("scale_bars", args);
        }

        public Chart VisualScale(double[] factors)
        {
            var args = new JsonObject();
            Put(args, "factors", factors);
            return Apply("visual_scale", args);
        }

        public Chart BorderRadius(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("border_radius", args);
        }

        public Chart Corners(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("corners", args);
        }

        public Chart Radius(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("radius", args);
        }

        public Chart BoxAnnotate(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("box_annotate", args);
        }

        public Chart Boxplot(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("boxplot", args);
        }

        public Chart Cadrage(string[] cols, string[]? rows = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "cols", cols);
            Put(args, "rows", rows);
            Put(args, "color", color);
            return Apply("cadrage", args);
        }

        public Chart ClusterFrame(string[] cols, string[]? rows = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "cols", cols);
            Put(args, "rows", rows);
            Put(args, "color", color);
            return Apply("cluster_frame", args);
        }

        public Chart FrameCols(string[] cols, string[]? rows = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "cols", cols);
            Put(args, "rows", rows);
            Put(args, "color", color);
            return Apply("frame_cols", args);
        }

        public Chart HighlightCols(string[] cols, string[]? rows = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "cols", cols);
            Put(args, "rows", rows);
            Put(args, "color", color);
            return Apply("highlight_cols", args);
        }

        public Chart Callout(long index, string text, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "text", text);
            Put(args, "color", color);
            return Apply("callout", args);
        }

        public Chart Annotate(long index, string text, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "text", text);
            Put(args, "color", color);
            return Apply("annotate", args);
        }

        public Chart FlagPoint(long index, string text, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "text", text);
            Put(args, "color", color);
            return Apply("flag_point", args);
        }

        public Chart PointOut(long index, string text, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "text", text);
            Put(args, "color", color);
            return Apply("point_out", args);
        }

        public Chart SpeechBubble(long index, string text, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "text", text);
            Put(args, "color", color);
            return Apply("speech_bubble", args);
        }

        public Chart Caption(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("caption", args);
        }

        public Chart Footnote(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("footnote", args);
        }

        public Chart ChangePoints(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("change_points", args);
        }

        public Chart RegimeChange(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("regime_change", args);
        }

        public Chart SpikeDetector(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("spike_detector", args);
        }

        public Chart Cluster(double eps, long? minSamples = null)
        {
            var args = new JsonObject();
            Put(args, "eps", eps);
            Put(args, "min_samples", minSamples);
            return Apply("cluster", args);
        }

        public Chart Dbscan(double eps, long? minSamples = null)
        {
            var args = new JsonObject();
            Put(args, "eps", eps);
            Put(args, "min_samples", minSamples);
            return Apply("dbscan", args);
        }

        public Chart ColorDensity()
        {
            var args = new JsonObject();
            return Apply("color_density", args);
        }

        public Chart DensityColor()
        {
            var args = new JsonObject();
            return Apply("density_color", args);
        }

        public Chart GradientByValue()
        {
            var args = new JsonObject();
            return Apply("gradient_by_value", args);
        }

        public Chart ColorHex(string color)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("color_hex", args);
        }

        public Chart Colorbar(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("colorbar", args);
        }

        public Chart ColorLegend(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("color_legend", args);
        }

        public Chart ColorScale(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("color_scale", args);
        }

        public Chart HeatLegend(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("heat_legend", args);
        }

        public Chart CompareTicker()
        {
            var args = new JsonObject();
            return Apply("compare_ticker", args);
        }

        public Chart CmpTicker()
        {
            var args = new JsonObject();
            return Apply("cmp_ticker", args);
        }

        public Chart Compose(Chart other, string? blend = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "blend", blend);
            return Apply("compose", args);
        }

        public Chart Blend(Chart other, string? blend = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "blend", blend);
            return Apply("blend", args);
        }

        public Chart LayerOn(Chart other, string? blend = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "blend", blend);
            return Apply("layer_on", args);
        }

        public Chart Overlay(Chart other, string? blend = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "blend", blend);
            return Apply("overlay", args);
        }

        public Chart CornerRadiusBars(string radius)
        {
            var args = new JsonObject();
            Put(args, "radius", radius);
            return Apply("corner_radius_bars", args);
        }

        public Chart BarRadius(string radius)
        {
            var args = new JsonObject();
            Put(args, "radius", radius);
            return Apply("bar_radius", args);
        }

        public Chart CorrelationBadge(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("correlation_badge", args);
        }

        public Chart Corr(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("corr", args);
        }

        public Chart Crosshair()
        {
            var args = new JsonObject();
            return Apply("crosshair", args);
        }

        public Chart Xhair()
        {
            var args = new JsonObject();
            return Apply("xhair", args);
        }

        public Chart CspSafe()
        {
            var args = new JsonObject();
            return Apply("csp_safe", args);
        }

        public Chart SafeCsp()
        {
            var args = new JsonObject();
            return Apply("safe_csp", args);
        }

        public Chart CumulativeLine(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("cumulative_line", args);
        }

        public Chart Cumline(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("cumline", args);
        }

        public Chart CutBars(double? step = null, long? gap = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            Put(args, "gap", gap);
            Put(args, "color", color);
            return Apply("cut_bars", args);
        }

        public Chart BarsCut(double? step = null, long? gap = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            Put(args, "gap", gap);
            Put(args, "color", color);
            return Apply("bars_cut", args);
        }

        public Chart TufteBars(double? step = null, long? gap = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            Put(args, "gap", gap);
            Put(args, "color", color);
            return Apply("tufte_bars", args);
        }

        public Chart UnitBars(double? step = null, long? gap = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            Put(args, "gap", gap);
            Put(args, "color", color);
            return Apply("unit_bars", args);
        }

        public Chart DeltaLabels(string? posColor = null, string? negColor = null)
        {
            var args = new JsonObject();
            Put(args, "pos_color", posColor);
            Put(args, "neg_color", negColor);
            return Apply("delta_labels", args);
        }

        public Chart Deltas(string? posColor = null, string? negColor = null)
        {
            var args = new JsonObject();
            Put(args, "pos_color", posColor);
            Put(args, "neg_color", negColor);
            return Apply("deltas", args);
        }

        public Chart PctChange(string? posColor = null, string? negColor = null)
        {
            var args = new JsonObject();
            Put(args, "pos_color", posColor);
            Put(args, "neg_color", negColor);
            return Apply("pct_change", args);
        }

        public Chart Desaturate(long[]? indices = null, double? factor = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "factor", factor);
            return Apply("desaturate", args);
        }

        public Chart Desat(long[]? indices = null, double? factor = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "factor", factor);
            return Apply("desat", args);
        }

        public Chart GrayscaleElements(long[]? indices = null, double? factor = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "factor", factor);
            return Apply("grayscale_elements", args);
        }

        public Chart Despine()
        {
            var args = new JsonObject();
            return Apply("despine", args);
        }

        public Chart NoSpines()
        {
            var args = new JsonObject();
            return Apply("no_spines", args);
        }

        public Chart Dev()
        {
            var args = new JsonObject();
            return Apply("dev", args);
        }

        public Chart Devmode()
        {
            var args = new JsonObject();
            return Apply("devmode", args);
        }

        public Chart Inspector()
        {
            var args = new JsonObject();
            return Apply("inspector", args);
        }

        public Chart LayoutInspector()
        {
            var args = new JsonObject();
            return Apply("layout_inspector", args);
        }

        public Chart DiffFromMean(string? posColor = null, string? negColor = null)
        {
            var args = new JsonObject();
            Put(args, "pos_color", posColor);
            Put(args, "neg_color", negColor);
            return Apply("diff_from_mean", args);
        }

        public Chart MeanDiff(string? posColor = null, string? negColor = null)
        {
            var args = new JsonObject();
            Put(args, "pos_color", posColor);
            Put(args, "neg_color", negColor);
            return Apply("mean_diff", args);
        }

        public Chart DimAbove(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_above", args);
        }

        public Chart AboveThreshold(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("above_threshold", args);
        }

        public Chart DimHigh(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_high", args);
        }

        public Chart DimOver(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_over", args);
        }

        public Chart FadeAbove(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("fade_above", args);
        }

        public Chart FadeOver(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("fade_over", args);
        }

        public Chart FocusBelow(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("focus_below", args);
        }

        public Chart HighlightBelow(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("highlight_below", args);
        }

        public Chart DimBelow(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_below", args);
        }

        public Chart BelowThreshold(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("below_threshold", args);
        }

        public Chart DimLow(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_low", args);
        }

        public Chart DimUnder(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("dim_under", args);
        }

        public Chart FadeBelow(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("fade_below", args);
        }

        public Chart FadeUnder(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("fade_under", args);
        }

        public Chart FocusAbove(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("focus_above", args);
        }

        public Chart HighlightAbove(double threshold, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "opacity", opacity);
            return Apply("highlight_above", args);
        }

        public Chart DimOthers(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("dim_others", args);
        }

        public Chart DimRest(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("dim_rest", args);
        }

        public Chart Downscale(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("downscale", args);
        }

        public Chart FadeOthers(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("fade_others", args);
        }

        public Chart Focus(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("focus", args);
        }

        public Chart HighlightTop(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("highlight_top", args);
        }

        public Chart Isolate(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("isolate", args);
        }

        public Chart KeepOnly(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("keep_only", args);
        }

        public Chart ShowOnly(long[] keep, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "keep", keep);
            Put(args, "opacity", opacity);
            return Apply("show_only", args);
        }

        public Chart Downsample(long? n = null, string? method = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "method", method);
            return Apply("downsample", args);
        }

        public Chart Decimate(long? n = null, string? method = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "method", method);
            return Apply("decimate", args);
        }

        public Chart Lod(long? n = null, string? method = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "method", method);
            return Apply("lod", args);
        }

        public Chart DrawTool(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("draw_tool", args);
        }

        public Chart AnnotateTool(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("annotate_tool", args);
        }

        public Chart Paintbrush(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("paintbrush", args);
        }

        public Chart Pen(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("pen", args);
        }

        public Chart Sketch(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("sketch", args);
        }

        public Chart Whiteboard(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("whiteboard", args);
        }

        public Chart ErrorBars(double margin, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "margin", margin);
            Put(args, "color", color);
            return Apply("error_bars", args);
        }

        public Chart Errorbar(double margin, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "margin", margin);
            Put(args, "color", color);
            return Apply("errorbar", args);
        }

        public Chart EventMarkers(long[] indices, string[] labels, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "labels", labels);
            Put(args, "color", color);
            return Apply("event_markers", args);
        }

        public Chart AnnotateEvents(long[] indices, string[] labels, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "labels", labels);
            Put(args, "color", color);
            return Apply("annotate_events", args);
        }

        public Chart EventLines(long[] indices, string[] labels, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "labels", labels);
            Put(args, "color", color);
            return Apply("event_lines", args);
        }

        public Chart MarkEvents(long[] indices, string[] labels, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "labels", labels);
            Put(args, "color", color);
            return Apply("mark_events", args);
        }

        public Chart Milestones(long[] indices, string[] labels, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "indices", indices);
            Put(args, "labels", labels);
            Put(args, "color", color);
            return Apply("milestones", args);
        }

        public Chart ExportButton()
        {
            var args = new JsonObject();
            return Apply("export_button", args);
        }

        public Chart DownloadButton()
        {
            var args = new JsonObject();
            return Apply("download_button", args);
        }

        public Chart ExportBtn()
        {
            var args = new JsonObject();
            return Apply("export_btn", args);
        }

        public Chart WithExportButton()
        {
            var args = new JsonObject();
            return Apply("with_export_button", args);
        }

        public Chart FillBetween(string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("fill_between", args);
        }

        public Chart AreaFill(string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("area_fill", args);
        }

        public Chart FillArea(string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("fill_area", args);
        }

        public Chart Flip()
        {
            var args = new JsonObject();
            return Apply("flip", args);
        }

        public Chart SwapAxes()
        {
            var args = new JsonObject();
            return Apply("swap_axes", args);
        }

        public Chart Transpose()
        {
            var args = new JsonObject();
            return Apply("transpose", args);
        }

        public Chart Flourish(double? density = null, long? seed = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "density", density);
            Put(args, "seed", seed);
            Put(args, "color", color);
            return Apply("flourish", args);
        }

        public Chart Dots(double? density = null, long? seed = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "density", density);
            Put(args, "seed", seed);
            Put(args, "color", color);
            return Apply("dots", args);
        }

        public Chart Grain(double? density = null, long? seed = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "density", density);
            Put(args, "seed", seed);
            Put(args, "color", color);
            return Apply("grain", args);
        }

        public Chart Particles(double? density = null, long? seed = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "density", density);
            Put(args, "seed", seed);
            Put(args, "color", color);
            return Apply("particles", args);
        }

        public Chart Texture(double? density = null, long? seed = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "density", density);
            Put(args, "seed", seed);
            Put(args, "color", color);
            return Apply("texture", args);
        }

        public Chart FocusMode()
        {
            var args = new JsonObject();
            return Apply("focus_mode", args);
        }

        public Chart HoverDimSlices()
        {
            var args = new JsonObject();
            return Apply("hover_dim_slices", args);
        }

        public Chart LayerFocus()
        {
            var args = new JsonObject();
            return Apply("layer_focus", args);
        }

        public Chart PlotlyFocus()
        {
            var args = new JsonObject();
            return Apply("plotly_focus", args);
        }

        public Chart SliceFocus()
        {
            var args = new JsonObject();
            return Apply("slice_focus", args);
        }

        public Chart SunburstFocus()
        {
            var args = new JsonObject();
            return Apply("sunburst_focus", args);
        }

        public Chart Font(string name)
        {
            var args = new JsonObject();
            Put(args, "name", name);
            return Apply("font", args);
        }

        public Chart FontFamily(string name)
        {
            var args = new JsonObject();
            Put(args, "name", name);
            return Apply("font_family", args);
        }

        public Chart SetFont(string name)
        {
            var args = new JsonObject();
            Put(args, "name", name);
            return Apply("set_font", args);
        }

        public Chart ForecastLine(long? periods = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "periods", periods);
            Put(args, "color", color);
            return Apply("forecast_line", args);
        }

        public Chart Extrapolate(long? periods = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "periods", periods);
            Put(args, "color", color);
            return Apply("extrapolate", args);
        }

        public Chart Forecast(long? periods = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "periods", periods);
            Put(args, "color", color);
            return Apply("forecast", args);
        }

        public Chart Frames(double[][] frames, long? speedMs = null, string[]? labels = null)
        {
            var args = new JsonObject();
            Put(args, "frames", frames);
            Put(args, "speed_ms", speedMs);
            Put(args, "labels", labels);
            return Apply("frames", args);
        }

        public Chart AnimateFrames(double[][] frames, long? speedMs = null, string[]? labels = null)
        {
            var args = new JsonObject();
            Put(args, "frames", frames);
            Put(args, "speed_ms", speedMs);
            Put(args, "labels", labels);
            return Apply("animate_frames", args);
        }

        public Chart FrameAnimation(double[][] frames, long? speedMs = null, string[]? labels = null)
        {
            var args = new JsonObject();
            Put(args, "frames", frames);
            Put(args, "speed_ms", speedMs);
            Put(args, "labels", labels);
            return Apply("frame_animation", args);
        }

        public Chart Play(double[][] frames, long? speedMs = null, string[]? labels = null)
        {
            var args = new JsonObject();
            Put(args, "frames", frames);
            Put(args, "speed_ms", speedMs);
            Put(args, "labels", labels);
            return Apply("play", args);
        }

        public Chart SliderAnimation(double[][] frames, long? speedMs = null, string[]? labels = null)
        {
            var args = new JsonObject();
            Put(args, "frames", frames);
            Put(args, "speed_ms", speedMs);
            Put(args, "labels", labels);
            return Apply("slider_animation", args);
        }

        public Chart Glow(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("glow", args);
        }

        public Chart Neon(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("neon", args);
        }

        public Chart Gradient(string? colorscale = null)
        {
            var args = new JsonObject();
            Put(args, "colorscale", colorscale);
            return Apply("gradient", args);
        }

        public Chart Colorize(string? colorscale = null)
        {
            var args = new JsonObject();
            Put(args, "colorscale", colorscale);
            return Apply("colorize", args);
        }

        public Chart RecolorByValue(string? colorscale = null)
        {
            var args = new JsonObject();
            Put(args, "colorscale", colorscale);
            return Apply("recolor_by_value", args);
        }

        public Chart ValueGradient(string? colorscale = null)
        {
            var args = new JsonObject();
            Put(args, "colorscale", colorscale);
            return Apply("value_gradient", args);
        }

        public Chart GridAt(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("grid_at", args);
        }

        public Chart Baseline(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("baseline", args);
        }

        public Chart RefLine(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("ref_line", args);
        }

        public Chart ThresholdLine(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("threshold_line", args);
        }

        public Chart ValueLine(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("value_line", args);
        }

        public Chart GridX()
        {
            var args = new JsonObject();
            return Apply("grid_x", args);
        }

        public Chart GridHorizontal()
        {
            var args = new JsonObject();
            return Apply("grid_horizontal", args);
        }

        public Chart XGrid()
        {
            var args = new JsonObject();
            return Apply("x_grid", args);
        }

        public Chart GridY()
        {
            var args = new JsonObject();
            return Apply("grid_y", args);
        }

        public Chart GridVertical()
        {
            var args = new JsonObject();
            return Apply("grid_vertical", args);
        }

        public Chart YGrid()
        {
            var args = new JsonObject();
            return Apply("y_grid", args);
        }

        public Chart Gridlines(bool? on = null)
        {
            var args = new JsonObject();
            Put(args, "on", on);
            return Apply("gridlines", args);
        }

        public Chart Group(string name, string? position = null)
        {
            var args = new JsonObject();
            Put(args, "name", name);
            Put(args, "position", position);
            return Apply("group", args);
        }

        public Chart TabGroup(string name, string? position = null)
        {
            var args = new JsonObject();
            Put(args, "name", name);
            Put(args, "position", position);
            return Apply("tab_group", args);
        }

        public Chart GroupHoverOpacity(double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "dim", dim);
            return Apply("group_hover_opacity", args);
        }

        public Chart GroupHover(double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "dim", dim);
            return Apply("group_hover", args);
        }

        public Chart HoverDim(double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "dim", dim);
            return Apply("hover_dim", args);
        }

        public Chart GrowthBadge(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("growth_badge", args);
        }

        public Chart Growth(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("growth", args);
        }

        public Chart Heatify(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("heatify", args);
        }

        public Chart HeatGauge(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("heat_gauge", args);
        }

        public Chart ValueHeatmap(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("value_heatmap", args);
        }

        public Chart HeightPx(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("height_px", args);
        }

        public Chart Height(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("height", args);
        }

        public Chart HideGrid()
        {
            var args = new JsonObject();
            return Apply("hide_grid", args);
        }

        public Chart NoGrid()
        {
            var args = new JsonObject();
            return Apply("no_grid", args);
        }

        public Chart Highlight(long index, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "color", color);
            return Apply("highlight", args);
        }

        public Chart Mark(long index, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "color", color);
            return Apply("mark", args);
        }

        public Chart Spotlight(long index, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "index", index);
            Put(args, "color", color);
            return Apply("spotlight", args);
        }

        public Chart HighlightGroup(string[] labels, double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "labels", labels);
            Put(args, "dim", dim);
            return Apply("highlight_group", args);
        }

        public Chart FocusGroup(string[] labels, double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "labels", labels);
            Put(args, "dim", dim);
            return Apply("focus_group", args);
        }

        public Chart HighlightLabels(string[] labels, double? dim = null)
        {
            var args = new JsonObject();
            Put(args, "labels", labels);
            Put(args, "dim", dim);
            return Apply("highlight_labels", args);
        }

        public Chart HighlightRange(long low, long high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("highlight_range", args);
        }

        public Chart HlRange(long low, long high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("hl_range", args);
        }

        public Chart IdxBand(long low, long high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("idx_band", args);
        }

        public Chart Hline(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("hline", args);
        }

        public Chart Hrule(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("hrule", args);
        }

        public Chart TargetLine(double value, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("target_line", args);
        }

        public Chart Horizontal()
        {
            var args = new JsonObject();
            return Apply("horizontal", args);
        }

        public Chart FlipH()
        {
            var args = new JsonObject();
            return Apply("flip_h", args);
        }

        public Chart Hbar()
        {
            var args = new JsonObject();
            return Apply("hbar", args);
        }

        public Chart Hover(bool? on = null)
        {
            var args = new JsonObject();
            Put(args, "on", on);
            return Apply("hover", args);
        }

        public Chart HoverFamily()
        {
            var args = new JsonObject();
            return Apply("hover_family", args);
        }

        public Chart FamilyHover()
        {
            var args = new JsonObject();
            return Apply("family_hover", args);
        }

        public Chart HighlightFamily()
        {
            var args = new JsonObject();
            return Apply("highlight_family", args);
        }

        public Chart HighlightLineage()
        {
            var args = new JsonObject();
            return Apply("highlight_lineage", args);
        }

        public Chart HoverGroup()
        {
            var args = new JsonObject();
            return Apply("hover_group", args);
        }

        public Chart HoverLineage()
        {
            var args = new JsonObject();
            return Apply("hover_lineage", args);
        }

        public Chart HoverSlots(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("hover_slots", args);
        }

        public Chart HoverData(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("hover_data", args);
        }

        public Chart HoverJson(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("hover_json", args);
        }

        public Chart SetHover(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("set_hover", args);
        }

        public Chart TooltipSlots(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("tooltip_slots", args);
        }

        public Chart WithHover(string slotsJson)
        {
            var args = new JsonObject();
            Put(args, "slots_json", slotsJson);
            return Apply("with_hover", args);
        }

        public Chart Hstack(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("hstack", args);
        }

        public Chart Columns(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("columns", args);
        }

        public Chart SideBySide(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("side_by_side", args);
        }

        public Chart TwoCol(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("two_col", args);
        }

        public Chart ImageBg(string url, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "url", url);
            Put(args, "opacity", opacity);
            return Apply("image_bg", args);
        }

        public Chart BackgroundImage(string url, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "url", url);
            Put(args, "opacity", opacity);
            return Apply("background_image", args);
        }

        public Chart BgImage(string url, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "url", url);
            Put(args, "opacity", opacity);
            return Apply("bg_image", args);
        }

        public Chart InjectCss(string css)
        {
            var args = new JsonObject();
            Put(args, "css", css);
            return Apply("inject_css", args);
        }

        public Chart Css(string css)
        {
            var args = new JsonObject();
            Put(args, "css", css);
            return Apply("css", args);
        }

        public Chart CustomCss(string css)
        {
            var args = new JsonObject();
            Put(args, "css", css);
            return Apply("custom_css", args);
        }

        public Chart InjectJs(string js)
        {
            var args = new JsonObject();
            Put(args, "js", js);
            return Apply("inject_js", args);
        }

        public Chart CustomJs(string js)
        {
            var args = new JsonObject();
            Put(args, "js", js);
            return Apply("custom_js", args);
        }

        public Chart Js(string js)
        {
            var args = new JsonObject();
            Put(args, "js", js);
            return Apply("js", args);
        }

        public Chart IqrBand(string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("iqr_band", args);
        }

        public Chart Iqr(string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("iqr", args);
        }

        public Chart LabelPosition(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("label_position", args);
        }

        public Chart LabelsAt(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("labels_at", args);
        }

        public Chart Lasso()
        {
            var args = new JsonObject();
            return Apply("lasso", args);
        }

        public Chart BoxSelect()
        {
            var args = new JsonObject();
            return Apply("box_select", args);
        }

        public Chart RectSelect()
        {
            var args = new JsonObject();
            return Apply("rect_select", args);
        }

        public Chart RubberBand()
        {
            var args = new JsonObject();
            return Apply("rubber_band", args);
        }

        public Chart Legend(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("legend", args);
        }

        public Chart ShowLeg(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("show_leg", args);
        }

        public Chart LegendOffset(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("legend_offset", args);
        }

        public Chart MoveLegend(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("move_legend", args);
        }

        public Chart ShiftLegend(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("shift_legend", args);
        }

        public Chart LegendPosition(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("legend_position", args);
        }

        public Chart LegPos(string? position = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("leg_pos", args);
        }

        public Chart LogScale()
        {
            var args = new JsonObject();
            return Apply("log_scale", args);
        }

        public Chart Logy()
        {
            var args = new JsonObject();
            return Apply("logy", args);
        }

        public Chart MaskCircle(double? cx = null, double? cy = null, double? r = null)
        {
            var args = new JsonObject();
            Put(args, "cx", cx);
            Put(args, "cy", cy);
            Put(args, "r", r);
            return Apply("mask_circle", args);
        }

        public Chart CircleMask(double? cx = null, double? cy = null, double? r = null)
        {
            var args = new JsonObject();
            Put(args, "cx", cx);
            Put(args, "cy", cy);
            Put(args, "r", r);
            return Apply("circle_mask", args);
        }

        public Chart ClipCircle(double? cx = null, double? cy = null, double? r = null)
        {
            var args = new JsonObject();
            Put(args, "cx", cx);
            Put(args, "cy", cy);
            Put(args, "r", r);
            return Apply("clip_circle", args);
        }

        public Chart RoundMask(double? cx = null, double? cy = null, double? r = null)
        {
            var args = new JsonObject();
            Put(args, "cx", cx);
            Put(args, "cy", cy);
            Put(args, "r", r);
            return Apply("round_mask", args);
        }

        public Chart MaskPoly(long? sides = null, double? rotation = null)
        {
            var args = new JsonObject();
            Put(args, "sides", sides);
            Put(args, "rotation", rotation);
            return Apply("mask_poly", args);
        }

        public Chart HexMask(long? sides = null, double? rotation = null)
        {
            var args = new JsonObject();
            Put(args, "sides", sides);
            Put(args, "rotation", rotation);
            return Apply("hex_mask", args);
        }

        public Chart PolygonMask(long? sides = null, double? rotation = null)
        {
            var args = new JsonObject();
            Put(args, "sides", sides);
            Put(args, "rotation", rotation);
            return Apply("polygon_mask", args);
        }

        public Chart ShapeMask(long? sides = null, double? rotation = null)
        {
            var args = new JsonObject();
            Put(args, "sides", sides);
            Put(args, "rotation", rotation);
            return Apply("shape_mask", args);
        }

        public Chart Mean(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("mean", args);
        }

        public Chart AvgLine(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("avg_line", args);
        }

        public Chart MeanLine(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("mean_line", args);
        }

        public Chart Median(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("median", args);
        }

        public Chart MedLine(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("med_line", args);
        }

        public Chart MedianLine(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("median_line", args);
        }

        public Chart MorphBg(string? fromColor = null, string? toColor = null, double? duration = null)
        {
            var args = new JsonObject();
            Put(args, "from_color", fromColor);
            Put(args, "to_color", toColor);
            Put(args, "duration", duration);
            return Apply("morph_bg", args);
        }

        public Chart AnimatedBg(string? fromColor = null, string? toColor = null, double? duration = null)
        {
            var args = new JsonObject();
            Put(args, "from_color", fromColor);
            Put(args, "to_color", toColor);
            Put(args, "duration", duration);
            return Apply("animated_bg", args);
        }

        public Chart GradientBg(string? fromColor = null, string? toColor = null, double? duration = null)
        {
            var args = new JsonObject();
            Put(args, "from_color", fromColor);
            Put(args, "to_color", toColor);
            Put(args, "duration", duration);
            return Apply("gradient_bg", args);
        }

        public Chart MorphGradient(string? fromColor = null, string? toColor = null, double? duration = null)
        {
            var args = new JsonObject();
            Put(args, "from_color", fromColor);
            Put(args, "to_color", toColor);
            Put(args, "duration", duration);
            return Apply("morph_gradient", args);
        }

        public Chart MovingAverage(long? window = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            return Apply("moving_average", args);
        }

        public Chart RollingMean(long? window = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            return Apply("rolling_mean", args);
        }

        public Chart NeonBloom(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("neon_bloom", args);
        }

        public Chart Bloom(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("bloom", args);
        }

        public Chart NeonGlow(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("neon_glow", args);
        }

        public Chart Plasma(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("plasma", args);
        }

        public Chart NiceXAxis(double? step = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            return Apply("nice_x_axis", args);
        }

        public Chart FormatXAxis(double? step = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            return Apply("format_x_axis", args);
        }

        public Chart RoundXTicks(double? step = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            return Apply("round_x_ticks", args);
        }

        public Chart XTicksNice(double? step = null)
        {
            var args = new JsonObject();
            Put(args, "step", step);
            return Apply("x_ticks_nice", args);
        }

        public Chart NoAxes()
        {
            var args = new JsonObject();
            return Apply("no_axes", args);
        }

        public Chart DropAxes()
        {
            var args = new JsonObject();
            return Apply("drop_axes", args);
        }

        public Chart HideAxes()
        {
            var args = new JsonObject();
            return Apply("hide_axes", args);
        }

        public Chart HideAxis()
        {
            var args = new JsonObject();
            return Apply("hide_axis", args);
        }

        public Chart NoAxis()
        {
            var args = new JsonObject();
            return Apply("no_axis", args);
        }

        public Chart RemoveAxes()
        {
            var args = new JsonObject();
            return Apply("remove_axes", args);
        }

        public Chart NoBackground()
        {
            var args = new JsonObject();
            return Apply("no_background", args);
        }

        public Chart NoBg()
        {
            var args = new JsonObject();
            return Apply("no_bg", args);
        }

        public Chart TransparentBg()
        {
            var args = new JsonObject();
            return Apply("transparent_bg", args);
        }

        public Chart NoHover()
        {
            var args = new JsonObject();
            return Apply("no_hover", args);
        }

        public Chart NoTooltip()
        {
            var args = new JsonObject();
            return Apply("no_tooltip", args);
        }

        public Chart NoLegend()
        {
            var args = new JsonObject();
            return Apply("no_legend", args);
        }

        public Chart HideLegend()
        {
            var args = new JsonObject();
            return Apply("hide_legend", args);
        }

        public Chart NoRingGap()
        {
            var args = new JsonObject();
            return Apply("no_ring_gap", args);
        }

        public Chart DisableRingGap()
        {
            var args = new JsonObject();
            return Apply("disable_ring_gap", args);
        }

        public Chart HideRingGap()
        {
            var args = new JsonObject();
            return Apply("hide_ring_gap", args);
        }

        public Chart NoRingGapControl()
        {
            var args = new JsonObject();
            return Apply("no_ring_gap_control", args);
        }

        public Chart NoSelect()
        {
            var args = new JsonObject();
            return Apply("no_select", args);
        }

        public Chart DisableSelect()
        {
            var args = new JsonObject();
            return Apply("disable_select", args);
        }

        public Chart NoTextSelect()
        {
            var args = new JsonObject();
            return Apply("no_text_select", args);
        }

        public Chart PreventSelect()
        {
            var args = new JsonObject();
            return Apply("prevent_select", args);
        }

        public Chart Unselectable()
        {
            var args = new JsonObject();
            return Apply("unselectable", args);
        }

        public Chart NoTitle()
        {
            var args = new JsonObject();
            return Apply("no_title", args);
        }

        public Chart HideTitle()
        {
            var args = new JsonObject();
            return Apply("hide_title", args);
        }

        public Chart NoValue()
        {
            var args = new JsonObject();
            return Apply("no_value", args);
        }

        public Chart HideValue()
        {
            var args = new JsonObject();
            return Apply("hide_value", args);
        }

        public Chart HideValues()
        {
            var args = new JsonObject();
            return Apply("hide_values", args);
        }

        public Chart NoDataLabels()
        {
            var args = new JsonObject();
            return Apply("no_data_labels", args);
        }

        public Chart NoValues()
        {
            var args = new JsonObject();
            return Apply("no_values", args);
        }

        public Chart NoXAxis()
        {
            var args = new JsonObject();
            return Apply("no_x_axis", args);
        }

        public Chart DropX()
        {
            var args = new JsonObject();
            return Apply("drop_x", args);
        }

        public Chart HideX()
        {
            var args = new JsonObject();
            return Apply("hide_x", args);
        }

        public Chart HideXAxis()
        {
            var args = new JsonObject();
            return Apply("hide_x_axis", args);
        }

        public Chart NoX()
        {
            var args = new JsonObject();
            return Apply("no_x", args);
        }

        public Chart RemoveX()
        {
            var args = new JsonObject();
            return Apply("remove_x", args);
        }

        public Chart NoYAxis()
        {
            var args = new JsonObject();
            return Apply("no_y_axis", args);
        }

        public Chart DropY()
        {
            var args = new JsonObject();
            return Apply("drop_y", args);
        }

        public Chart HideY()
        {
            var args = new JsonObject();
            return Apply("hide_y", args);
        }

        public Chart HideYAxis()
        {
            var args = new JsonObject();
            return Apply("hide_y_axis", args);
        }

        public Chart NoY()
        {
            var args = new JsonObject();
            return Apply("no_y", args);
        }

        public Chart RemoveY()
        {
            var args = new JsonObject();
            return Apply("remove_y", args);
        }

        public Chart Orient3d(string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "mode", mode);
            return Apply("orient3d", args);
        }

        public Chart Orientation3d(string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "mode", mode);
            return Apply("orientation3d", args);
        }

        public Chart Rotate3d(string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "mode", mode);
            return Apply("rotate3d", args);
        }

        public Chart Tilt3d(string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "mode", mode);
            return Apply("tilt3d", args);
        }

        public Chart Outliers(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("outliers", args);
        }

        public Chart Anomalies(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("anomalies", args);
        }

        public Chart FlagOutliers(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("flag_outliers", args);
        }

        public Chart ScatterOutliers(double? thresholdStd = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_std", thresholdStd);
            Put(args, "color", color);
            return Apply("scatter_outliers", args);
        }

        public Chart Outline(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("outline", args);
        }

        public Chart Border(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("border", args);
        }

        public Chart Stroke(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("stroke", args);
        }

        public Chart Palette(long[] colors)
        {
            var args = new JsonObject();
            Put(args, "colors", colors);
            return Apply("palette", args);
        }

        public Chart ParetoMarker(double? thresholdPct = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_pct", thresholdPct);
            Put(args, "color", color);
            return Apply("pareto_marker", args);
        }

        public Chart EightyTwenty(double? thresholdPct = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_pct", thresholdPct);
            Put(args, "color", color);
            return Apply("eighty_twenty", args);
        }

        public Chart Pareto(double? thresholdPct = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "threshold_pct", thresholdPct);
            Put(args, "color", color);
            return Apply("pareto", args);
        }

        public Chart PatternOverlay(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("pattern_overlay", args);
        }

        public Chart FillPattern(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("fill_pattern", args);
        }

        public Chart Hatch(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("hatch", args);
        }

        public Chart Hatching(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("hatching", args);
        }

        public Chart PatternFill(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("pattern_fill", args);
        }

        public Chart ShapeTexture(string? pattern = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "pattern", pattern);
            Put(args, "opacity", opacity);
            return Apply("shape_texture", args);
        }

        public Chart PctOfTotal(long? decimals = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "decimals", decimals);
            Put(args, "color", color);
            return Apply("pct_of_total", args);
        }

        public Chart Pct(long? decimals = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "decimals", decimals);
            Put(args, "color", color);
            return Apply("pct", args);
        }

        public Chart PercentileBand(double lowPct, double highPct, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low_pct", lowPct);
            Put(args, "high_pct", highPct);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("percentile_band", args);
        }

        public Chart PctBand(double lowPct, double highPct, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low_pct", lowPct);
            Put(args, "high_pct", highPct);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("pct_band", args);
        }

        public Chart Pick()
        {
            var args = new JsonObject();
            return Apply("pick", args);
        }

        public Chart ElementCompare()
        {
            var args = new JsonObject();
            return Apply("element_compare", args);
        }

        public Chart SelectCompare()
        {
            var args = new JsonObject();
            return Apply("select_compare", args);
        }

        public Chart PngButton()
        {
            var args = new JsonObject();
            return Apply("png_button", args);
        }

        public Chart DownloadPng()
        {
            var args = new JsonObject();
            return Apply("download_png", args);
        }

        public Chart ExportPngButton()
        {
            var args = new JsonObject();
            return Apply("export_png_button", args);
        }

        public Chart PngDownload()
        {
            var args = new JsonObject();
            return Apply("png_download", args);
        }

        public Chart Pulse(double? duration = null, long[]? index = null, double? above = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "duration", duration);
            Put(args, "index", index);
            Put(args, "above", above);
            Put(args, "color", color);
            return Apply("pulse", args);
        }

        public Chart Beacon(double? duration = null, long[]? index = null, double? above = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "duration", duration);
            Put(args, "index", index);
            Put(args, "above", above);
            Put(args, "color", color);
            return Apply("beacon", args);
        }

        public Chart Blink(double? duration = null, long[]? index = null, double? above = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "duration", duration);
            Put(args, "index", index);
            Put(args, "above", above);
            Put(args, "color", color);
            return Apply("blink", args);
        }

        public Chart RangeButtons()
        {
            var args = new JsonObject();
            return Apply("range_buttons", args);
        }

        public Chart DateButtons()
        {
            var args = new JsonObject();
            return Apply("date_buttons", args);
        }

        public Chart QuickRange()
        {
            var args = new JsonObject();
            return Apply("quick_range", args);
        }

        public Chart RangeSelector()
        {
            var args = new JsonObject();
            return Apply("range_selector", args);
        }

        public Chart TimeRangeButtons()
        {
            var args = new JsonObject();
            return Apply("time_range_buttons", args);
        }

        public Chart RangeSlider()
        {
            var args = new JsonObject();
            return Apply("range_slider", args);
        }

        public Chart DateRange()
        {
            var args = new JsonObject();
            return Apply("date_range", args);
        }

        public Chart FilterRange()
        {
            var args = new JsonObject();
            return Apply("filter_range", args);
        }

        public Chart Slider()
        {
            var args = new JsonObject();
            return Apply("slider", args);
        }

        public Chart TimeSlider()
        {
            var args = new JsonObject();
            return Apply("time_slider", args);
        }

        public Chart RankBadges(long? topN = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "top_n", topN);
            Put(args, "color", color);
            return Apply("rank_badges", args);
        }

        public Chart Ranks(long? topN = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "top_n", topN);
            Put(args, "color", color);
            return Apply("ranks", args);
        }

        public Chart RankLabels(bool? ascending = null)
        {
            var args = new JsonObject();
            Put(args, "ascending", ascending);
            return Apply("rank_labels", args);
        }

        public Chart FullRanks(bool? ascending = null)
        {
            var args = new JsonObject();
            Put(args, "ascending", ascending);
            return Apply("full_ranks", args);
        }

        public Chart RankAll(bool? ascending = null)
        {
            var args = new JsonObject();
            Put(args, "ascending", ascending);
            return Apply("rank_all", args);
        }

        public Chart ReferenceBand(double low, double high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("reference_band", args);
        }

        public Chart RefBand(double low, double high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("ref_band", args);
        }

        public Chart TargetZone(double low, double high, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "low", low);
            Put(args, "high", high);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("target_zone", args);
        }

        public Chart Responsive()
        {
            var args = new JsonObject();
            return Apply("responsive", args);
        }

        public Chart AutoSize()
        {
            var args = new JsonObject();
            return Apply("auto_size", args);
        }

        public Chart Fluid()
        {
            var args = new JsonObject();
            return Apply("fluid", args);
        }

        public Chart RollingMedian(long? window = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            return Apply("rolling_median", args);
        }

        public Chart MedianTrend(long? window = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            return Apply("median_trend", args);
        }

        public Chart RobustAverage(long? window = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            return Apply("robust_average", args);
        }

        public Chart RollingStdBand(long? window = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("rolling_std_band", args);
        }

        public Chart BollingerBand(long? window = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("bollinger_band", args);
        }

        public Chart VolatilityBand(long? window = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "window", window);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("volatility_band", args);
        }

        public Chart Rotate(long? deg = null)
        {
            var args = new JsonObject();
            Put(args, "deg", deg);
            return Apply("rotate", args);
        }

        public Chart Spin(long? deg = null)
        {
            var args = new JsonObject();
            Put(args, "deg", deg);
            return Apply("spin", args);
        }

        public Chart RotateLabels(long angle)
        {
            var args = new JsonObject();
            Put(args, "angle", angle);
            return Apply("rotate_labels", args);
        }

        public Chart TiltLabels(long angle)
        {
            var args = new JsonObject();
            Put(args, "angle", angle);
            return Apply("tilt_labels", args);
        }

        public Chart Scale(double factor)
        {
            var args = new JsonObject();
            Put(args, "factor", factor);
            return Apply("scale", args);
        }

        public Chart Resize(double factor)
        {
            var args = new JsonObject();
            Put(args, "factor", factor);
            return Apply("resize", args);
        }

        public Chart ScatterRegression(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("scatter_regression", args);
        }

        public Chart Lmplot(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("lmplot", args);
        }

        public Chart RegressionLine(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("regression_line", args);
        }

        public Chart SecondaryY(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("secondary_y", args);
        }

        public Chart DualAxis(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("dual_axis", args);
        }

        public Chart RightAxis(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("right_axis", args);
        }

        public Chart SecondAxis(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("second_axis", args);
        }

        public Chart TwinAxis(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("twin_axis", args);
        }

        public Chart Y2(double[] values, string? color = null, string? label = null)
        {
            var args = new JsonObject();
            Put(args, "values", values);
            Put(args, "color", color);
            Put(args, "label", label);
            return Apply("y2", args);
        }

        public Chart SegmentBars()
        {
            var args = new JsonObject();
            return Apply("segment_bars", args);
        }

        public Chart SetBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("set_bg", args);
        }

        public Chart Background(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("background", args);
        }

        public Chart Bg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("bg", args);
        }

        public Chart SetFontSize(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("set_font_size", args);
        }

        public Chart FontSize(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("font_size", args);
        }

        public Chart SetFrame(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("set_frame", args);
        }

        public Chart Frame(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("frame", args);
        }

        public Chart SetMargin(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("set_margin", args);
        }

        public Chart Margin(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("margin", args);
        }

        public Chart SetOpacity(double value)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            return Apply("set_opacity", args);
        }

        public Chart Alpha(double value)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            return Apply("alpha", args);
        }

        public Chart Opacity(double value)
        {
            var args = new JsonObject();
            Put(args, "value", value);
            return Apply("opacity", args);
        }

        public Chart SetPadding(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("set_padding", args);
        }

        public Chart Padding(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("padding", args);
        }

        public Chart Shadow(long? blur = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "blur", blur);
            Put(args, "color", color);
            return Apply("shadow", args);
        }

        public Chart DropShadow(long? blur = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "blur", blur);
            Put(args, "color", color);
            return Apply("drop_shadow", args);
        }

        public Chart ShowGrid()
        {
            var args = new JsonObject();
            return Apply("show_grid", args);
        }

        public Chart Grid()
        {
            var args = new JsonObject();
            return Apply("grid", args);
        }

        public Chart ShowLabels(string? position = null, string[]? labels = null, string[]? colors = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            Put(args, "labels", labels);
            Put(args, "colors", colors);
            return Apply("show_labels", args);
        }

        public Chart Labels(string? position = null, string[]? labels = null, string[]? colors = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            Put(args, "labels", labels);
            Put(args, "colors", colors);
            return Apply("labels", args);
        }

        public Chart LegendLabels(string? position = null, string[]? labels = null, string[]? colors = null)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            Put(args, "labels", labels);
            Put(args, "colors", colors);
            return Apply("legend_labels", args);
        }

        public Chart ShowLegend()
        {
            var args = new JsonObject();
            return Apply("show_legend", args);
        }

        public Chart Leg()
        {
            var args = new JsonObject();
            return Apply("leg", args);
        }

        public Chart ShowTitle()
        {
            var args = new JsonObject();
            return Apply("show_title", args);
        }

        public Chart TitleOn()
        {
            var args = new JsonObject();
            return Apply("title_on", args);
        }

        public Chart SigmaBands(double? n = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("sigma_bands", args);
        }

        public Chart ControlBand(double? n = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("control_band", args);
        }

        public Chart ProcessBand(double? n = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("process_band", args);
        }

        public Chart StdEnvelope(double? n = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "n", n);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("std_envelope", args);
        }

        public Chart Size(long? width = null, long? height = null)
        {
            var args = new JsonObject();
            Put(args, "width", width);
            Put(args, "height", height);
            return Apply("size", args);
        }

        public Chart SortBy(string? order = null)
        {
            var args = new JsonObject();
            Put(args, "order", order);
            return Apply("sort_by", args);
        }

        public Chart OrderBy(string? order = null)
        {
            var args = new JsonObject();
            Put(args, "order", order);
            return Apply("order_by", args);
        }

        public Chart Sort(string? order = null)
        {
            var args = new JsonObject();
            Put(args, "order", order);
            return Apply("sort", args);
        }

        public Chart SortOrder(string? order = null)
        {
            var args = new JsonObject();
            Put(args, "order", order);
            return Apply("sort_order", args);
        }

        public Chart SparseGrid()
        {
            var args = new JsonObject();
            return Apply("sparse_grid", args);
        }

        public Chart DashedGrid()
        {
            var args = new JsonObject();
            return Apply("dashed_grid", args);
        }

        public Chart DottedGrid()
        {
            var args = new JsonObject();
            return Apply("dotted_grid", args);
        }

        public Chart Stamp(string text, double? x = null, double? y = null, double? size = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "size", size);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("stamp", args);
        }

        public Chart BigText(string text, double? x = null, double? y = null, double? size = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "size", size);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("big_text", args);
        }

        public Chart LabelStamp(string text, double? x = null, double? y = null, double? size = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "size", size);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("label_stamp", args);
        }

        public Chart WatermarkText(string text, double? x = null, double? y = null, double? size = null, string? color = null, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "x", x);
            Put(args, "y", y);
            Put(args, "size", size);
            Put(args, "color", color);
            Put(args, "opacity", opacity);
            return Apply("watermark_text", args);
        }

        public Chart StatsBadge(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("stats_badge", args);
        }

        public Chart DescribeBadge(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("describe_badge", args);
        }

        public Chart KpiStats(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("kpi_stats", args);
        }

        public Chart StatsPanel(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("stats_panel", args);
        }

        public Chart SummaryBadge(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("summary_badge", args);
        }

        public Chart Subtitle(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("subtitle", args);
        }

        public Chart Sub(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("sub", args);
        }

        public Chart TextAngle(long degrees)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("text_angle", args);
        }

        public Chart RotateText(long degrees)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("rotate_text", args);
        }

        public Chart TextAuto(string? format = null, string? position = null, long? angle = null, long? fontSize = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "format", format);
            Put(args, "position", position);
            Put(args, "angle", angle);
            Put(args, "font_size", fontSize);
            Put(args, "color", color);
            return Apply("text_auto", args);
        }

        public Chart AutoText(string? format = null, string? position = null, long? angle = null, long? fontSize = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "format", format);
            Put(args, "position", position);
            Put(args, "angle", angle);
            Put(args, "font_size", fontSize);
            Put(args, "color", color);
            return Apply("auto_text", args);
        }

        public Chart DataLabels(string? format = null, string? position = null, long? angle = null, long? fontSize = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "format", format);
            Put(args, "position", position);
            Put(args, "angle", angle);
            Put(args, "font_size", fontSize);
            Put(args, "color", color);
            return Apply("data_labels", args);
        }

        public Chart TextFont(string? family = null, long? size = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "family", family);
            Put(args, "size", size);
            Put(args, "color", color);
            return Apply("text_font", args);
        }

        public Chart FontText(string? family = null, long? size = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "family", family);
            Put(args, "size", size);
            Put(args, "color", color);
            return Apply("font_text", args);
        }

        public Chart TextPosition(string position)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("text_position", args);
        }

        public Chart TextPos(string position)
        {
            var args = new JsonObject();
            Put(args, "position", position);
            return Apply("text_pos", args);
        }

        public Chart ThresholdCrossings(double threshold, string? upColor = null, string? downColor = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "up_color", upColor);
            Put(args, "down_color", downColor);
            return Apply("threshold_crossings", args);
        }

        public Chart CrossPoints(double threshold, string? upColor = null, string? downColor = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "up_color", upColor);
            Put(args, "down_color", downColor);
            return Apply("cross_points", args);
        }

        public Chart CrossingMarkers(double threshold, string? upColor = null, string? downColor = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "up_color", upColor);
            Put(args, "down_color", downColor);
            return Apply("crossing_markers", args);
        }

        public Chart ThresholdMarkers(double threshold, string? upColor = null, string? downColor = null)
        {
            var args = new JsonObject();
            Put(args, "threshold", threshold);
            Put(args, "up_color", upColor);
            Put(args, "down_color", downColor);
            return Apply("threshold_markers", args);
        }

        public Chart Title(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("title", args);
        }

        public Chart TitleColor(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("title_color", args);
        }

        public Chart Tc(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("tc", args);
        }

        public Chart TtlColor(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("ttl_color", args);
        }

        public Chart TitleOffset(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("title_offset", args);
        }

        public Chart MoveTitle(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("move_title", args);
        }

        public Chart ShiftTitle(long? dx = null, long? dy = null)
        {
            var args = new JsonObject();
            Put(args, "dx", dx);
            Put(args, "dy", dy);
            return Apply("shift_title", args);
        }

        public Chart TitleSize(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("title_size", args);
        }

        public Chart TtlSize(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("ttl_size", args);
        }

        public Chart Trace(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("trace", args);
        }

        public Chart AddLine(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("add_line", args);
        }

        public Chart AnnotateLine(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("annotate_line", args);
        }

        public Chart Draw(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("draw", args);
        }

        public Chart DrawLine(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("draw_line", args);
        }

        public Chart Guideline(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("guideline", args);
        }

        public Chart Line(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("line", args);
        }

        public Chart MarkerLine(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("marker_line", args);
        }

        public Chart OverlayLine(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("overlay_line", args);
        }

        public Chart Rule(double? x1 = null, double? y1 = null, double? x2 = null, double? y2 = null, string? color = null, string? dash = null, double? width = null, bool? vertical = null, double[]? values = null)
        {
            var args = new JsonObject();
            Put(args, "x1", x1);
            Put(args, "y1", y1);
            Put(args, "x2", x2);
            Put(args, "y2", y2);
            Put(args, "color", color);
            Put(args, "dash", dash);
            Put(args, "width", width);
            Put(args, "vertical", vertical);
            Put(args, "values", values);
            return Apply("rule", args);
        }

        public Chart Trendline(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("trendline", args);
        }

        public Chart Regline(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("regline", args);
        }

        public Chart Trend(string? color = null, double? width = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            Put(args, "width", width);
            return Apply("trend", args);
        }

        public Chart TurningPoints(string? peakColor = null, string? troughColor = null)
        {
            var args = new JsonObject();
            Put(args, "peak_color", peakColor);
            Put(args, "trough_color", troughColor);
            return Apply("turning_points", args);
        }

        public Chart LocalExtrema(string? peakColor = null, string? troughColor = null)
        {
            var args = new JsonObject();
            Put(args, "peak_color", peakColor);
            Put(args, "trough_color", troughColor);
            return Apply("local_extrema", args);
        }

        public Chart PeakFinder(string? peakColor = null, string? troughColor = null)
        {
            var args = new JsonObject();
            Put(args, "peak_color", peakColor);
            Put(args, "trough_color", troughColor);
            return Apply("peak_finder", args);
        }

        public Chart PeaksTroughs(string? peakColor = null, string? troughColor = null)
        {
            var args = new JsonObject();
            Put(args, "peak_color", peakColor);
            Put(args, "trough_color", troughColor);
            return Apply("peaks_troughs", args);
        }

        public Chart SwingPoints(string? peakColor = null, string? troughColor = null)
        {
            var args = new JsonObject();
            Put(args, "peak_color", peakColor);
            Put(args, "trough_color", troughColor);
            return Apply("swing_points", args);
        }

        public Chart UniformText(long? minSize = null, string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "min_size", minSize);
            Put(args, "mode", mode);
            return Apply("uniform_text", args);
        }

        public Chart Uniform(long? minSize = null, string? mode = null)
        {
            var args = new JsonObject();
            Put(args, "min_size", minSize);
            Put(args, "mode", mode);
            return Apply("uniform", args);
        }

        public Chart ValueLabels(long? decimals = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "decimals", decimals);
            Put(args, "color", color);
            return Apply("value_labels", args);
        }

        public Chart BarLabels(long? decimals = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "decimals", decimals);
            Put(args, "color", color);
            return Apply("bar_labels", args);
        }

        public Chart Vlabels(long? decimals = null, string? color = null)
        {
            var args = new JsonObject();
            Put(args, "decimals", decimals);
            Put(args, "color", color);
            return Apply("vlabels", args);
        }

        public Chart VoidBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("void_bg", args);
        }

        public Chart CosmosBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("cosmos_bg", args);
        }

        public Chart DarkBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("dark_bg", args);
        }

        public Chart NightBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("night_bg", args);
        }

        public Chart SpaceBg(string? color = null)
        {
            var args = new JsonObject();
            Put(args, "color", color);
            return Apply("space_bg", args);
        }

        public Chart Vstack(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("vstack", args);
        }

        public Chart Rows(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("rows", args);
        }

        public Chart Stack(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("stack", args);
        }

        public Chart TwoRow(Chart other, long? gap = null)
        {
            var args = new JsonObject();
            Put(args, "other", other?.Html);
            Put(args, "gap", gap);
            return Apply("two_row", args);
        }

        public Chart Watermark(string text, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "opacity", opacity);
            return Apply("watermark", args);
        }

        public Chart Wm(string text, double? opacity = null)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            Put(args, "opacity", opacity);
            return Apply("wm", args);
        }

        public Chart WidthPx(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("width_px", args);
        }

        public Chart Width(long px)
        {
            var args = new JsonObject();
            Put(args, "px", px);
            return Apply("width", args);
        }

        public Chart XLabel(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("x_label", args);
        }

        public Chart XLabelsRotation(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("x_labels_rotation", args);
        }

        public Chart RotateXLabels(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("rotate_x_labels", args);
        }

        public Chart TiltX(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("tilt_x", args);
        }

        public Chart XLabelAngle(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("x_label_angle", args);
        }

        public Chart YLabel(string text)
        {
            var args = new JsonObject();
            Put(args, "text", text);
            return Apply("y_label", args);
        }

        public Chart YLabelsRotation(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("y_labels_rotation", args);
        }

        public Chart RotateYLabels(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("rotate_y_labels", args);
        }

        public Chart TiltY(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("tilt_y", args);
        }

        public Chart YLabelAngle(long? degrees = null)
        {
            var args = new JsonObject();
            Put(args, "degrees", degrees);
            return Apply("y_label_angle", args);
        }

        public Chart Zoom()
        {
            var args = new JsonObject();
            return Apply("zoom", args);
        }

        public Chart Magnify()
        {
            var args = new JsonObject();
            return Apply("magnify", args);
        }

        public Chart ZscoreHeat()
        {
            var args = new JsonObject();
            return Apply("zscore_heat", args);
        }

        public Chart Heatbars()
        {
            var args = new JsonObject();
            return Apply("heatbars", args);
        }

        public Chart Zheat()
        {
            var args = new JsonObject();
            return Apply("zheat", args);
        }
    }

    public static class Charts
    {
        private static Chart Build(string name, object? args) =>
            Api.Call(name, args is null ? "{}" : JsonSerializer.Serialize(args));

        public static Chart ArcDiagram(object? args = null) => Build("arc_diagram", args);

        public static Chart ArcDiagram3d(object? args = null) => Build("arc_diagram3d", args);

        public static Chart Area(object? args = null) => Build("area", args);

        public static Chart Area3d(object? args = null) => Build("area3d", args);

        public static Chart Bar(object? args = null) => Build("bar", args);

        public static Chart Bar3d(object? args = null) => Build("bar_3d", args);

        public static Chart Boxplot(object? args = null) => Build("boxplot", args);

        public static Chart Boxplot3d(object? args = null) => Build("boxplot3d", args);

        public static Chart Bubble(object? args = null) => Build("bubble", args);

        public static Chart Bubble3d(object? args = null) => Build("bubble3d", args);

        public static Chart BubbleMap(object? args = null) => Build("bubble_map", args);

        public static Chart BubbleMap3d(object? args = null) => Build("bubble_map3d", args);

        public static Chart Bullet(object? args = null) => Build("bullet", args);

        public static Chart Bullet3d(object? args = null) => Build("bullet3d", args);

        public static Chart Candlestick(object? args = null) => Build("candlestick", args);

        public static Chart Candlestick3d(object? args = null) => Build("candlestick3d", args);

        public static Chart Cartogram(object? args = null) => Build("cartogram", args);

        public static Chart Cartogram3d(object? args = null) => Build("cartogram3d", args);

        public static Chart Chord(object? args = null) => Build("chord", args);

        public static Chart Chord3d(object? args = null) => Build("chord3d", args);

        public static Chart Choropleth(object? args = null) => Build("choropleth", args);

        public static Chart Choropleth3d(object? args = null) => Build("choropleth3d", args);

        public static Chart CirclePack(object? args = null) => Build("circle_pack", args);

        public static Chart CirclePack3d(object? args = null) => Build("circle_pack3d", args);

        public static Chart Circos(object? args = null) => Build("circos", args);

        public static Chart ContourMap(object? args = null) => Build("contour_map", args);

        public static Chart ContourMap3d(object? args = null) => Build("contour_map3d", args);

        public static Chart Correlogram(object? args = null) => Build("correlogram", args);

        public static Chart Correlogram3d(object? args = null) => Build("correlogram3d", args);

        public static Chart Dendrogram(object? args = null) => Build("dendrogram", args);

        public static Chart Dendrogram3d(object? args = null) => Build("dendrogram3d", args);

        public static Chart Dumbbell(object? args = null) => Build("dumbbell", args);

        public static Chart Dumbbell3d(object? args = null) => Build("dumbbell3d", args);

        public static Chart Eventplot(object? args = null) => Build("eventplot", args);

        public static Chart Eventplot3d(object? args = null) => Build("eventplot3d", args);

        public static Chart FlowMap(object? args = null) => Build("flow_map", args);

        public static Chart FlowMap3d(object? args = null) => Build("flow_map3d", args);

        public static Chart Funnel(object? args = null) => Build("funnel", args);

        public static Chart Funnel3d(object? args = null) => Build("funnel3d", args);

        public static Chart Gantt(object? args = null) => Build("gantt", args);

        public static Chart Gantt3d(object? args = null) => Build("gantt3d", args);

        public static Chart Gauge(object? args = null) => Build("gauge", args);

        public static Chart Gauge3d(object? args = null) => Build("gauge3d", args);

        public static Chart Globe(object? args = null) => Build("globe", args);

        public static Chart GraticuleMap(object? args = null) => Build("graticule_map", args);

        public static Chart GraticuleMap3d(object? args = null) => Build("graticule_map3d", args);

        public static Chart Heatmap(object? args = null) => Build("heatmap", args);

        public static Chart Heatmap3d(object? args = null) => Build("heatmap3d", args);

        public static Chart Hexbin(object? args = null) => Build("hexbin", args);

        public static Chart Hexbin3d(object? args = null) => Build("hexbin3d", args);

        public static Chart Histogram(object? args = null) => Build("histogram", args);

        public static Chart Histogram3d(object? args = null) => Build("histogram3d", args);

        public static Chart Hive(object? args = null) => Build("hive", args);

        public static Chart Hive3d(object? args = null) => Build("hive3d", args);

        public static Chart Icicle(object? args = null) => Build("icicle", args);

        public static Chart Icicle3d(object? args = null) => Build("icicle3d", args);

        public static Chart Joint(object? args = null) => Build("joint", args);

        public static Chart Kde(object? args = null) => Build("kde", args);

        public static Chart Kde3d(object? args = null) => Build("kde3d", args);

        public static Chart Line(object? args = null) => Build("line", args);

        public static Chart Line3d(object? args = null) => Build("line_3d", args);

        public static Chart Lollipop(object? args = null) => Build("lollipop", args);

        public static Chart Lollipop3d(object? args = null) => Build("lollipop3d", args);

        public static Chart Orbita(object? args = null) => Build("orbita", args);

        public static Chart Orbita3d(object? args = null) => Build("orbita3d", args);

        public static Chart Parallel(object? args = null) => Build("parallel", args);

        public static Chart Parallel3d(object? args = null) => Build("parallel3d", args);

        public static Chart Parcats(object? args = null) => Build("parcats", args);

        public static Chart Parcats3d(object? args = null) => Build("parcats3d", args);

        public static Chart Pie(object? args = null) => Build("pie", args);

        public static Chart Pie3d(object? args = null) => Build("pie3d", args);

        public static Chart PlotWeb(object? args = null) => Build("plot_web", args);

        public static Chart PlotWeb3d(object? args = null) => Build("plot_web3d", args);

        public static Chart Pulse(object? args = null) => Build("pulse", args);

        public static Chart Pulse3d(object? args = null) => Build("pulse3d", args);

        public static Chart Radar(object? args = null) => Build("radar", args);

        public static Chart Radar3d(object? args = null) => Build("radar3d", args);

        public static Chart Ridgeline(object? args = null) => Build("ridgeline", args);

        public static Chart Ridgeline3d(object? args = null) => Build("ridgeline3d", args);

        public static Chart Sankey(object? args = null) => Build("sankey", args);

        public static Chart Sankey3d(object? args = null) => Build("sankey3d", args);

        public static Chart Scatter(object? args = null) => Build("scatter", args);

        public static Chart Scatter3d(object? args = null) => Build("scatter3d", args);

        public static Chart Scatterternary(object? args = null) => Build("scatterternary", args);

        public static Chart Scatterternary3d(object? args = null) => Build("scatterternary3d", args);

        public static Chart Slope(object? args = null) => Build("slope", args);

        public static Chart Slope3d(object? args = null) => Build("slope3d", args);

        public static Chart Splom(object? args = null) => Build("splom", args);

        public static Chart Splom3d(object? args = null) => Build("splom3d", args);

        public static Chart StackedBar3d(object? args = null) => Build("stacked_bar3d", args);

        public static Chart Stackplot(object? args = null) => Build("stackplot", args);

        public static Chart Stackplot3d(object? args = null) => Build("stackplot3d", args);

        public static Chart Sunburst(object? args = null) => Build("sunburst", args);

        public static Chart Sunburst3d(object? args = null) => Build("sunburst3d", args);

        public static Chart Treemap(object? args = null) => Build("treemap", args);

        public static Chart Treemap3d(object? args = null) => Build("treemap3d", args);

        public static Chart VectorFieldMap(object? args = null) => Build("vector_field_map", args);

        public static Chart VectorFieldMap3d(object? args = null) => Build("vector_field_map3d", args);

        public static Chart Venn(object? args = null) => Build("venn", args);

        public static Chart Venn3d(object? args = null) => Build("venn3d", args);

        public static Chart Violin(object? args = null) => Build("violin", args);

        public static Chart Violin3d(object? args = null) => Build("violin3d", args);

        public static Chart Waterfall(object? args = null) => Build("waterfall", args);

        public static Chart Waterfall3d(object? args = null) => Build("waterfall3d", args);

        public static Chart Wordcloud(object? args = null) => Build("wordcloud", args);

        public static Chart Wordcloud3d(object? args = null) => Build("wordcloud3d", args);
    }
}

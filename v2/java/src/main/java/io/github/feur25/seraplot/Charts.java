package io.github.feur25.seraplot;

import java.util.Map;

public final class Charts {

    private Charts() {
    }

    public static Chart arcDiagram(String json) {
        return Api.call("arc_diagram", json);
    }

    public static Chart arcDiagram(Map<String, Object> args) {
        return Api.call("arc_diagram", Json.serialize(args));
    }

    public static Chart arcDiagram3d(String json) {
        return Api.call("arc_diagram3d", json);
    }

    public static Chart arcDiagram3d(Map<String, Object> args) {
        return Api.call("arc_diagram3d", Json.serialize(args));
    }

    public static Chart area(String json) {
        return Api.call("area", json);
    }

    public static Chart area(Map<String, Object> args) {
        return Api.call("area", Json.serialize(args));
    }

    public static Chart area3d(String json) {
        return Api.call("area3d", json);
    }

    public static Chart area3d(Map<String, Object> args) {
        return Api.call("area3d", Json.serialize(args));
    }

    public static Chart bar(String json) {
        return Api.call("bar", json);
    }

    public static Chart bar(Map<String, Object> args) {
        return Api.call("bar", Json.serialize(args));
    }

    public static Chart bar3d(String json) {
        return Api.call("bar_3d", json);
    }

    public static Chart bar3d(Map<String, Object> args) {
        return Api.call("bar_3d", Json.serialize(args));
    }

    public static Chart boxplot(String json) {
        return Api.call("boxplot", json);
    }

    public static Chart boxplot(Map<String, Object> args) {
        return Api.call("boxplot", Json.serialize(args));
    }

    public static Chart boxplot3d(String json) {
        return Api.call("boxplot3d", json);
    }

    public static Chart boxplot3d(Map<String, Object> args) {
        return Api.call("boxplot3d", Json.serialize(args));
    }

    public static Chart bubble(String json) {
        return Api.call("bubble", json);
    }

    public static Chart bubble(Map<String, Object> args) {
        return Api.call("bubble", Json.serialize(args));
    }

    public static Chart bubble3d(String json) {
        return Api.call("bubble3d", json);
    }

    public static Chart bubble3d(Map<String, Object> args) {
        return Api.call("bubble3d", Json.serialize(args));
    }

    public static Chart bubbleMap(String json) {
        return Api.call("bubble_map", json);
    }

    public static Chart bubbleMap(Map<String, Object> args) {
        return Api.call("bubble_map", Json.serialize(args));
    }

    public static Chart bubbleMap3d(String json) {
        return Api.call("bubble_map3d", json);
    }

    public static Chart bubbleMap3d(Map<String, Object> args) {
        return Api.call("bubble_map3d", Json.serialize(args));
    }

    public static Chart bullet(String json) {
        return Api.call("bullet", json);
    }

    public static Chart bullet(Map<String, Object> args) {
        return Api.call("bullet", Json.serialize(args));
    }

    public static Chart bullet3d(String json) {
        return Api.call("bullet3d", json);
    }

    public static Chart bullet3d(Map<String, Object> args) {
        return Api.call("bullet3d", Json.serialize(args));
    }

    public static Chart candlestick(String json) {
        return Api.call("candlestick", json);
    }

    public static Chart candlestick(Map<String, Object> args) {
        return Api.call("candlestick", Json.serialize(args));
    }

    public static Chart candlestick3d(String json) {
        return Api.call("candlestick3d", json);
    }

    public static Chart candlestick3d(Map<String, Object> args) {
        return Api.call("candlestick3d", Json.serialize(args));
    }

    public static Chart cartogram(String json) {
        return Api.call("cartogram", json);
    }

    public static Chart cartogram(Map<String, Object> args) {
        return Api.call("cartogram", Json.serialize(args));
    }

    public static Chart cartogram3d(String json) {
        return Api.call("cartogram3d", json);
    }

    public static Chart cartogram3d(Map<String, Object> args) {
        return Api.call("cartogram3d", Json.serialize(args));
    }

    public static Chart chord(String json) {
        return Api.call("chord", json);
    }

    public static Chart chord(Map<String, Object> args) {
        return Api.call("chord", Json.serialize(args));
    }

    public static Chart chord3d(String json) {
        return Api.call("chord3d", json);
    }

    public static Chart chord3d(Map<String, Object> args) {
        return Api.call("chord3d", Json.serialize(args));
    }

    public static Chart choropleth(String json) {
        return Api.call("choropleth", json);
    }

    public static Chart choropleth(Map<String, Object> args) {
        return Api.call("choropleth", Json.serialize(args));
    }

    public static Chart choropleth3d(String json) {
        return Api.call("choropleth3d", json);
    }

    public static Chart choropleth3d(Map<String, Object> args) {
        return Api.call("choropleth3d", Json.serialize(args));
    }

    public static Chart circlePack(String json) {
        return Api.call("circle_pack", json);
    }

    public static Chart circlePack(Map<String, Object> args) {
        return Api.call("circle_pack", Json.serialize(args));
    }

    public static Chart circlePack3d(String json) {
        return Api.call("circle_pack3d", json);
    }

    public static Chart circlePack3d(Map<String, Object> args) {
        return Api.call("circle_pack3d", Json.serialize(args));
    }

    public static Chart circos(String json) {
        return Api.call("circos", json);
    }

    public static Chart circos(Map<String, Object> args) {
        return Api.call("circos", Json.serialize(args));
    }

    public static Chart contourMap(String json) {
        return Api.call("contour_map", json);
    }

    public static Chart contourMap(Map<String, Object> args) {
        return Api.call("contour_map", Json.serialize(args));
    }

    public static Chart contourMap3d(String json) {
        return Api.call("contour_map3d", json);
    }

    public static Chart contourMap3d(Map<String, Object> args) {
        return Api.call("contour_map3d", Json.serialize(args));
    }

    public static Chart correlogram(String json) {
        return Api.call("correlogram", json);
    }

    public static Chart correlogram(Map<String, Object> args) {
        return Api.call("correlogram", Json.serialize(args));
    }

    public static Chart correlogram3d(String json) {
        return Api.call("correlogram3d", json);
    }

    public static Chart correlogram3d(Map<String, Object> args) {
        return Api.call("correlogram3d", Json.serialize(args));
    }

    public static Chart dendrogram(String json) {
        return Api.call("dendrogram", json);
    }

    public static Chart dendrogram(Map<String, Object> args) {
        return Api.call("dendrogram", Json.serialize(args));
    }

    public static Chart dendrogram3d(String json) {
        return Api.call("dendrogram3d", json);
    }

    public static Chart dendrogram3d(Map<String, Object> args) {
        return Api.call("dendrogram3d", Json.serialize(args));
    }

    public static Chart dumbbell(String json) {
        return Api.call("dumbbell", json);
    }

    public static Chart dumbbell(Map<String, Object> args) {
        return Api.call("dumbbell", Json.serialize(args));
    }

    public static Chart dumbbell3d(String json) {
        return Api.call("dumbbell3d", json);
    }

    public static Chart dumbbell3d(Map<String, Object> args) {
        return Api.call("dumbbell3d", Json.serialize(args));
    }

    public static Chart eventplot(String json) {
        return Api.call("eventplot", json);
    }

    public static Chart eventplot(Map<String, Object> args) {
        return Api.call("eventplot", Json.serialize(args));
    }

    public static Chart eventplot3d(String json) {
        return Api.call("eventplot3d", json);
    }

    public static Chart eventplot3d(Map<String, Object> args) {
        return Api.call("eventplot3d", Json.serialize(args));
    }

    public static Chart flowMap(String json) {
        return Api.call("flow_map", json);
    }

    public static Chart flowMap(Map<String, Object> args) {
        return Api.call("flow_map", Json.serialize(args));
    }

    public static Chart flowMap3d(String json) {
        return Api.call("flow_map3d", json);
    }

    public static Chart flowMap3d(Map<String, Object> args) {
        return Api.call("flow_map3d", Json.serialize(args));
    }

    public static Chart funnel(String json) {
        return Api.call("funnel", json);
    }

    public static Chart funnel(Map<String, Object> args) {
        return Api.call("funnel", Json.serialize(args));
    }

    public static Chart funnel3d(String json) {
        return Api.call("funnel3d", json);
    }

    public static Chart funnel3d(Map<String, Object> args) {
        return Api.call("funnel3d", Json.serialize(args));
    }

    public static Chart gantt(String json) {
        return Api.call("gantt", json);
    }

    public static Chart gantt(Map<String, Object> args) {
        return Api.call("gantt", Json.serialize(args));
    }

    public static Chart gantt3d(String json) {
        return Api.call("gantt3d", json);
    }

    public static Chart gantt3d(Map<String, Object> args) {
        return Api.call("gantt3d", Json.serialize(args));
    }

    public static Chart gauge(String json) {
        return Api.call("gauge", json);
    }

    public static Chart gauge(Map<String, Object> args) {
        return Api.call("gauge", Json.serialize(args));
    }

    public static Chart gauge3d(String json) {
        return Api.call("gauge3d", json);
    }

    public static Chart gauge3d(Map<String, Object> args) {
        return Api.call("gauge3d", Json.serialize(args));
    }

    public static Chart globe(String json) {
        return Api.call("globe", json);
    }

    public static Chart globe(Map<String, Object> args) {
        return Api.call("globe", Json.serialize(args));
    }

    public static Chart graticuleMap(String json) {
        return Api.call("graticule_map", json);
    }

    public static Chart graticuleMap(Map<String, Object> args) {
        return Api.call("graticule_map", Json.serialize(args));
    }

    public static Chart graticuleMap3d(String json) {
        return Api.call("graticule_map3d", json);
    }

    public static Chart graticuleMap3d(Map<String, Object> args) {
        return Api.call("graticule_map3d", Json.serialize(args));
    }

    public static Chart heatmap(String json) {
        return Api.call("heatmap", json);
    }

    public static Chart heatmap(Map<String, Object> args) {
        return Api.call("heatmap", Json.serialize(args));
    }

    public static Chart heatmap3d(String json) {
        return Api.call("heatmap3d", json);
    }

    public static Chart heatmap3d(Map<String, Object> args) {
        return Api.call("heatmap3d", Json.serialize(args));
    }

    public static Chart hexbin(String json) {
        return Api.call("hexbin", json);
    }

    public static Chart hexbin(Map<String, Object> args) {
        return Api.call("hexbin", Json.serialize(args));
    }

    public static Chart hexbin3d(String json) {
        return Api.call("hexbin3d", json);
    }

    public static Chart hexbin3d(Map<String, Object> args) {
        return Api.call("hexbin3d", Json.serialize(args));
    }

    public static Chart histogram(String json) {
        return Api.call("histogram", json);
    }

    public static Chart histogram(Map<String, Object> args) {
        return Api.call("histogram", Json.serialize(args));
    }

    public static Chart histogram3d(String json) {
        return Api.call("histogram3d", json);
    }

    public static Chart histogram3d(Map<String, Object> args) {
        return Api.call("histogram3d", Json.serialize(args));
    }

    public static Chart hive(String json) {
        return Api.call("hive", json);
    }

    public static Chart hive(Map<String, Object> args) {
        return Api.call("hive", Json.serialize(args));
    }

    public static Chart hive3d(String json) {
        return Api.call("hive3d", json);
    }

    public static Chart hive3d(Map<String, Object> args) {
        return Api.call("hive3d", Json.serialize(args));
    }

    public static Chart icicle(String json) {
        return Api.call("icicle", json);
    }

    public static Chart icicle(Map<String, Object> args) {
        return Api.call("icicle", Json.serialize(args));
    }

    public static Chart icicle3d(String json) {
        return Api.call("icicle3d", json);
    }

    public static Chart icicle3d(Map<String, Object> args) {
        return Api.call("icicle3d", Json.serialize(args));
    }

    public static Chart joint(String json) {
        return Api.call("joint", json);
    }

    public static Chart joint(Map<String, Object> args) {
        return Api.call("joint", Json.serialize(args));
    }

    public static Chart kde(String json) {
        return Api.call("kde", json);
    }

    public static Chart kde(Map<String, Object> args) {
        return Api.call("kde", Json.serialize(args));
    }

    public static Chart kde3d(String json) {
        return Api.call("kde3d", json);
    }

    public static Chart kde3d(Map<String, Object> args) {
        return Api.call("kde3d", Json.serialize(args));
    }

    public static Chart line(String json) {
        return Api.call("line", json);
    }

    public static Chart line(Map<String, Object> args) {
        return Api.call("line", Json.serialize(args));
    }

    public static Chart line3d(String json) {
        return Api.call("line_3d", json);
    }

    public static Chart line3d(Map<String, Object> args) {
        return Api.call("line_3d", Json.serialize(args));
    }

    public static Chart lollipop(String json) {
        return Api.call("lollipop", json);
    }

    public static Chart lollipop(Map<String, Object> args) {
        return Api.call("lollipop", Json.serialize(args));
    }

    public static Chart lollipop3d(String json) {
        return Api.call("lollipop3d", json);
    }

    public static Chart lollipop3d(Map<String, Object> args) {
        return Api.call("lollipop3d", Json.serialize(args));
    }

    public static Chart orbita(String json) {
        return Api.call("orbita", json);
    }

    public static Chart orbita(Map<String, Object> args) {
        return Api.call("orbita", Json.serialize(args));
    }

    public static Chart orbita3d(String json) {
        return Api.call("orbita3d", json);
    }

    public static Chart orbita3d(Map<String, Object> args) {
        return Api.call("orbita3d", Json.serialize(args));
    }

    public static Chart parallel(String json) {
        return Api.call("parallel", json);
    }

    public static Chart parallel(Map<String, Object> args) {
        return Api.call("parallel", Json.serialize(args));
    }

    public static Chart parallel3d(String json) {
        return Api.call("parallel3d", json);
    }

    public static Chart parallel3d(Map<String, Object> args) {
        return Api.call("parallel3d", Json.serialize(args));
    }

    public static Chart parcats(String json) {
        return Api.call("parcats", json);
    }

    public static Chart parcats(Map<String, Object> args) {
        return Api.call("parcats", Json.serialize(args));
    }

    public static Chart parcats3d(String json) {
        return Api.call("parcats3d", json);
    }

    public static Chart parcats3d(Map<String, Object> args) {
        return Api.call("parcats3d", Json.serialize(args));
    }

    public static Chart pie(String json) {
        return Api.call("pie", json);
    }

    public static Chart pie(Map<String, Object> args) {
        return Api.call("pie", Json.serialize(args));
    }

    public static Chart pie3d(String json) {
        return Api.call("pie3d", json);
    }

    public static Chart pie3d(Map<String, Object> args) {
        return Api.call("pie3d", Json.serialize(args));
    }

    public static Chart plotWeb(String json) {
        return Api.call("plot_web", json);
    }

    public static Chart plotWeb(Map<String, Object> args) {
        return Api.call("plot_web", Json.serialize(args));
    }

    public static Chart plotWeb3d(String json) {
        return Api.call("plot_web3d", json);
    }

    public static Chart plotWeb3d(Map<String, Object> args) {
        return Api.call("plot_web3d", Json.serialize(args));
    }

    public static Chart pulse(String json) {
        return Api.call("pulse", json);
    }

    public static Chart pulse(Map<String, Object> args) {
        return Api.call("pulse", Json.serialize(args));
    }

    public static Chart pulse3d(String json) {
        return Api.call("pulse3d", json);
    }

    public static Chart pulse3d(Map<String, Object> args) {
        return Api.call("pulse3d", Json.serialize(args));
    }

    public static Chart radar(String json) {
        return Api.call("radar", json);
    }

    public static Chart radar(Map<String, Object> args) {
        return Api.call("radar", Json.serialize(args));
    }

    public static Chart radar3d(String json) {
        return Api.call("radar3d", json);
    }

    public static Chart radar3d(Map<String, Object> args) {
        return Api.call("radar3d", Json.serialize(args));
    }

    public static Chart ridgeline(String json) {
        return Api.call("ridgeline", json);
    }

    public static Chart ridgeline(Map<String, Object> args) {
        return Api.call("ridgeline", Json.serialize(args));
    }

    public static Chart ridgeline3d(String json) {
        return Api.call("ridgeline3d", json);
    }

    public static Chart ridgeline3d(Map<String, Object> args) {
        return Api.call("ridgeline3d", Json.serialize(args));
    }

    public static Chart sankey(String json) {
        return Api.call("sankey", json);
    }

    public static Chart sankey(Map<String, Object> args) {
        return Api.call("sankey", Json.serialize(args));
    }

    public static Chart sankey3d(String json) {
        return Api.call("sankey3d", json);
    }

    public static Chart sankey3d(Map<String, Object> args) {
        return Api.call("sankey3d", Json.serialize(args));
    }

    public static Chart scatter(String json) {
        return Api.call("scatter", json);
    }

    public static Chart scatter(Map<String, Object> args) {
        return Api.call("scatter", Json.serialize(args));
    }

    public static Chart scatter3d(String json) {
        return Api.call("scatter3d", json);
    }

    public static Chart scatter3d(Map<String, Object> args) {
        return Api.call("scatter3d", Json.serialize(args));
    }

    public static Chart scatterternary(String json) {
        return Api.call("scatterternary", json);
    }

    public static Chart scatterternary(Map<String, Object> args) {
        return Api.call("scatterternary", Json.serialize(args));
    }

    public static Chart scatterternary3d(String json) {
        return Api.call("scatterternary3d", json);
    }

    public static Chart scatterternary3d(Map<String, Object> args) {
        return Api.call("scatterternary3d", Json.serialize(args));
    }

    public static Chart slope(String json) {
        return Api.call("slope", json);
    }

    public static Chart slope(Map<String, Object> args) {
        return Api.call("slope", Json.serialize(args));
    }

    public static Chart slope3d(String json) {
        return Api.call("slope3d", json);
    }

    public static Chart slope3d(Map<String, Object> args) {
        return Api.call("slope3d", Json.serialize(args));
    }

    public static Chart splom(String json) {
        return Api.call("splom", json);
    }

    public static Chart splom(Map<String, Object> args) {
        return Api.call("splom", Json.serialize(args));
    }

    public static Chart splom3d(String json) {
        return Api.call("splom3d", json);
    }

    public static Chart splom3d(Map<String, Object> args) {
        return Api.call("splom3d", Json.serialize(args));
    }

    public static Chart stackedBar3d(String json) {
        return Api.call("stacked_bar3d", json);
    }

    public static Chart stackedBar3d(Map<String, Object> args) {
        return Api.call("stacked_bar3d", Json.serialize(args));
    }

    public static Chart stackplot(String json) {
        return Api.call("stackplot", json);
    }

    public static Chart stackplot(Map<String, Object> args) {
        return Api.call("stackplot", Json.serialize(args));
    }

    public static Chart stackplot3d(String json) {
        return Api.call("stackplot3d", json);
    }

    public static Chart stackplot3d(Map<String, Object> args) {
        return Api.call("stackplot3d", Json.serialize(args));
    }

    public static Chart sunburst(String json) {
        return Api.call("sunburst", json);
    }

    public static Chart sunburst(Map<String, Object> args) {
        return Api.call("sunburst", Json.serialize(args));
    }

    public static Chart sunburst3d(String json) {
        return Api.call("sunburst3d", json);
    }

    public static Chart sunburst3d(Map<String, Object> args) {
        return Api.call("sunburst3d", Json.serialize(args));
    }

    public static Chart treemap(String json) {
        return Api.call("treemap", json);
    }

    public static Chart treemap(Map<String, Object> args) {
        return Api.call("treemap", Json.serialize(args));
    }

    public static Chart treemap3d(String json) {
        return Api.call("treemap3d", json);
    }

    public static Chart treemap3d(Map<String, Object> args) {
        return Api.call("treemap3d", Json.serialize(args));
    }

    public static Chart vectorFieldMap(String json) {
        return Api.call("vector_field_map", json);
    }

    public static Chart vectorFieldMap(Map<String, Object> args) {
        return Api.call("vector_field_map", Json.serialize(args));
    }

    public static Chart vectorFieldMap3d(String json) {
        return Api.call("vector_field_map3d", json);
    }

    public static Chart vectorFieldMap3d(Map<String, Object> args) {
        return Api.call("vector_field_map3d", Json.serialize(args));
    }

    public static Chart venn(String json) {
        return Api.call("venn", json);
    }

    public static Chart venn(Map<String, Object> args) {
        return Api.call("venn", Json.serialize(args));
    }

    public static Chart venn3d(String json) {
        return Api.call("venn3d", json);
    }

    public static Chart venn3d(Map<String, Object> args) {
        return Api.call("venn3d", Json.serialize(args));
    }

    public static Chart violin(String json) {
        return Api.call("violin", json);
    }

    public static Chart violin(Map<String, Object> args) {
        return Api.call("violin", Json.serialize(args));
    }

    public static Chart violin3d(String json) {
        return Api.call("violin3d", json);
    }

    public static Chart violin3d(Map<String, Object> args) {
        return Api.call("violin3d", Json.serialize(args));
    }

    public static Chart waterfall(String json) {
        return Api.call("waterfall", json);
    }

    public static Chart waterfall(Map<String, Object> args) {
        return Api.call("waterfall", Json.serialize(args));
    }

    public static Chart waterfall3d(String json) {
        return Api.call("waterfall3d", json);
    }

    public static Chart waterfall3d(Map<String, Object> args) {
        return Api.call("waterfall3d", Json.serialize(args));
    }

    public static Chart wordcloud(String json) {
        return Api.call("wordcloud", json);
    }

    public static Chart wordcloud(Map<String, Object> args) {
        return Api.call("wordcloud", Json.serialize(args));
    }

    public static Chart wordcloud3d(String json) {
        return Api.call("wordcloud3d", json);
    }

    public static Chart wordcloud3d(Map<String, Object> args) {
        return Api.call("wordcloud3d", Json.serialize(args));
    }
}

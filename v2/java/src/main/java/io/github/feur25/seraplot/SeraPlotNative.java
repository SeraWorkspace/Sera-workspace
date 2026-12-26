package io.github.feur25.seraplot;

import com.sun.jna.Library;
import com.sun.jna.Pointer;

interface SeraPlotNative extends Library {

    void seraplot_free(Pointer ptr);

    Pointer sera_call(String name, String json);
    Pointer sera_last_error();
    Pointer sera_list();
    Pointer sera_version();
    Pointer sera_params_json(String chart, String variant);
    Pointer sera_required_params_json(String chart, String variant);
    Pointer sera_chart_variants_json();
    Pointer sera_chart_themes_json();
    Pointer sera_scenes3d_json();
    Pointer sera_docs_json();
    Pointer sera_themes_list();
    void sera_set_theme(String name);
    void sera_set_bg(String color);
    void sera_reset_bg();
    Pointer sera_demos_list();
    Pointer sera_demo_code(String name, String variant);
    Pointer sera_chart_aliases_json();
    boolean sera_alias_add(String method, String alias);
    boolean sera_alias_remove(String method, String alias);
    void sera_alias_reset();
    Pointer sera_alias_list();
    Pointer sera_alias_resolve(String name);
    Pointer sera_alias_save(String path);
    boolean sera_alias_load(String path);
    boolean sera_alias_load_json(String json);

    Pointer sera_chart_from_html(String html);
    Pointer sera_chart_html(Pointer chart);
    void sera_chart_free(Pointer chart);
    Pointer sera_chart_to_svg(Pointer chart);
    Pointer sera_chart_call(Pointer chart, String method, String argsJson);
    Pointer sera_chart_methods_json();

    Pointer sera_pulse_call(String html, String name, String json);
}

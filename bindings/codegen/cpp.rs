pub(super) fn gen_cpp_header() -> String {
    let mut s = String::new();
    s.push_str("#pragma once\n#include <algorithm>\n#include <stdexcept>\n#include <string>\n#include <vector>\nextern \"C\" {\n");
    s.push_str("    void seraplot_free(char* ptr);\n");
    s.push_str(CPP_INTROSPECTION_EXTERN_DECLS);
    s.push_str("}\nnamespace seraplot {\n");
    s.push_str("    inline void free_str(char* p) { seraplot_free(p); }\n");
    s.push_str(CPP_ERROR);
    s.push_str(CPP_INTROSPECTION_WRAPPERS);
    s.push_str("}\n");
    s
}

const CPP_INTROSPECTION_EXTERN_DECLS: &str = "    char* sera_call(const char* name, const char* json);
    char* sera_last_error();
    char* sera_last_error_field(const char* name);
    char* sera_list();
    char* sera_version();
    char* sera_params_json(const char* chart, const char* variant);
    char* sera_required_params_json(const char* chart, const char* variant);
    char* sera_chart_variants_json();
    char* sera_chart_themes_json();
    char* sera_scenes3d_json();
    char* sera_docs_json();
    char* sera_themes_list();
    void sera_set_theme(const char* name);
    void sera_set_bg(const char* color);
    void sera_reset_bg();
    char* sera_demos_list();
    char* sera_demo_code(const char* name, const char* variant);
    char* sera_chart_aliases_json();
    bool sera_alias_add(const char* method, const char* alias);
    bool sera_alias_remove(const char* method, const char* alias);
    void sera_alias_reset();
    char* sera_alias_list();
    char* sera_alias_resolve(const char* name);
    char* sera_alias_save(const char* path);
    bool sera_alias_load(const char* path);
    bool sera_alias_load_json(const char* json);
    void* sera_chart_from_html(const char* html);
    char* sera_chart_html(void* chart);
    void sera_chart_free(void* chart);
    void* sera_chart_call(void* chart, const char* method, const char* argsJson);
    char* sera_chart_to_svg(void* chart);
    char* sera_chart_methods_json();
";

const CPP_ERROR: &str = "    inline std::string lastErrorField(const char* name) {
        char* r = sera_last_error_field(name);
        std::string out(r ? r : \"\"); free_str(r); return out;
    }
    inline std::vector<std::string> lastErrorLines(const char* name) {
        const std::string text = lastErrorField(name);
        std::vector<std::string> lines;
        std::size_t start = 0;
        while (start < text.size()) {
            const std::size_t end = std::min(text.find('\\n', start), text.size());
            lines.push_back(text.substr(start, end - start));
            start = end + 1;
        }
        return lines;
    }
    class Error : public std::runtime_error {
    public:
        const std::string code = lastErrorField(\"code\");
        const std::string name = lastErrorField(\"class\");
        const std::string function = lastErrorField(\"function\");
        const std::string variant = lastErrorField(\"variant\");
        const std::string argument = lastErrorField(\"argument\");
        const std::string problem = lastErrorField(\"problem\");
        const std::string received = lastErrorField(\"received\");
        const std::string expected = lastErrorField(\"expected\");
        const std::string fix = lastErrorField(\"fix\");
        const std::vector<std::string> choices = lastErrorLines(\"choices\");
        const std::string others = lastErrorField(\"others\");
        static Error last() { return Error(lastErrorField(\"message\")); }
    private:
        explicit Error(const std::string& message) : std::runtime_error(message) {}
    };
";

const CPP_INTROSPECTION_WRAPPERS: &str = "    inline std::string call_by_name(const std::string& name, const std::string& json) {
        char* r = sera_call(name.c_str(), json.c_str());
        if (!r) throw Error::last();
        std::string out(r); free_str(r); return out;
    }
    inline std::string list() {
        char* r = sera_list();
        std::string out(r); free_str(r); return out;
    }
    inline std::string version() {
        char* r = sera_version();
        std::string out(r); free_str(r); return out;
    }
    inline std::string params(const char* chart = nullptr, const char* variant = nullptr) {
        char* r = sera_params_json(chart, variant);
        std::string out(r); free_str(r); return out;
    }
    inline std::string requiredParams(const char* chart = nullptr, const char* variant = nullptr) {
        char* r = sera_required_params_json(chart, variant);
        std::string out(r); free_str(r); return out;
    }
    inline std::string chartVariants() {
        char* r = sera_chart_variants_json();
        std::string out(r); free_str(r); return out;
    }
    inline std::string chartThemes() {
        char* r = sera_chart_themes_json();
        std::string out(r); free_str(r); return out;
    }
    inline std::string scenes3d() {
        char* r = sera_scenes3d_json();
        std::string out(r); free_str(r); return out;
    }
    inline std::string docs() {
        char* r = sera_docs_json();
        std::string out(r); free_str(r); return out;
    }
    inline std::string themes() {
        char* r = sera_themes_list();
        std::string out(r); free_str(r); return out;
    }
    inline void setTheme(const std::string& name) {
        sera_set_theme(name.c_str());
        if (!lastErrorField(\"code\").empty()) throw Error::last();
    }
    inline void setBackground(const std::string& color) { sera_set_bg(color.c_str()); }
    inline void resetBackground() { sera_reset_bg(); }
    inline std::string demos() {
        char* r = sera_demos_list();
        std::string out(r); free_str(r); return out;
    }
    inline std::string demoCode(const std::string& name, const char* variant = nullptr) {
        char* r = sera_demo_code(name.c_str(), variant);
        std::string out(r); free_str(r); return out;
    }
    inline std::string chartAliases() {
        char* r = sera_chart_aliases_json();
        std::string out(r); free_str(r); return out;
    }
    inline bool aliasAdd(const std::string& method, const std::string& alias) {
        return sera_alias_add(method.c_str(), alias.c_str());
    }
    inline bool aliasRemove(const std::string& method, const std::string& alias) {
        return sera_alias_remove(method.c_str(), alias.c_str());
    }
    inline void aliasReset() { sera_alias_reset(); }
    inline std::string aliasList() {
        char* r = sera_alias_list();
        std::string out(r); free_str(r); return out;
    }
    inline std::string aliasResolve(const std::string& name) {
        char* r = sera_alias_resolve(name.c_str());
        std::string out(r); free_str(r); return out;
    }
    inline std::string aliasSave(const char* path = nullptr) {
        char* r = sera_alias_save(path);
        std::string out(r ? r : \"\"); free_str(r); return out;
    }
    inline bool aliasLoad(const char* path = nullptr) { return sera_alias_load(path); }
    inline bool aliasLoadJson(const std::string& json) { return sera_alias_load_json(json.c_str()); }
    inline std::string chartMethods() {
        char* r = sera_chart_methods_json();
        std::string out(r); free_str(r); return out;
    }
";

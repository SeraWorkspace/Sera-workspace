#nullable enable
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
namespace SeraPlot {
    public static partial class Api {
        [DllImport("seraplot", EntryPoint = "seraplot_free", CallingConvention = CallingConvention.Cdecl)]
        private static extern void Free(IntPtr ptr);

        private static string PtrToStringUtf8(IntPtr ptr) {
#if NETFRAMEWORK
            if (ptr == IntPtr.Zero) return string.Empty;
            var len = 0;
            while (Marshal.ReadByte(ptr, len) != 0) len++;
            var bytes = new byte[len];
            Marshal.Copy(ptr, bytes, 0, len);
            return System.Text.Encoding.UTF8.GetString(bytes);
#else
            return Marshal.PtrToStringUTF8(ptr) ?? string.Empty;
#endif
        }

        private static string Call(IntPtr ptr) {
            var r = PtrToStringUtf8(ptr);
            Free(ptr); return r;
        }


        [DllImport("seraplot", EntryPoint = "sera_call", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _call_by_name([MarshalAs(UnmanagedType.LPUTF8Str)] string name, [MarshalAs(UnmanagedType.LPUTF8Str)] string json);
        public static Chart CallByName(string name, string json) => new Chart(Checked(_call_by_name(name, json)));

        [DllImport("seraplot", EntryPoint = "sera_last_error", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _last_error();
        public static string LastError() => Call(_last_error());

        private static string Checked(IntPtr ptr) {
            if (ptr == IntPtr.Zero) throw SeraPlotException.Last();
            return Call(ptr);
        }

        [DllImport("seraplot", EntryPoint = "sera_list", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _list();
        public static string List() => Call(_list());

        [DllImport("seraplot", EntryPoint = "sera_version", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _version();
        public static string Version() => Call(_version());

        [DllImport("seraplot", EntryPoint = "sera_params_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _params_json([MarshalAs(UnmanagedType.LPUTF8Str)] string? chart, [MarshalAs(UnmanagedType.LPUTF8Str)] string? variant);
        public static string Params(string? chart = null, string? variant = null) => Call(_params_json(chart, variant));

        [DllImport("seraplot", EntryPoint = "sera_required_params_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _required_params_json([MarshalAs(UnmanagedType.LPUTF8Str)] string? chart, [MarshalAs(UnmanagedType.LPUTF8Str)] string? variant);
        public static string RequiredParams(string? chart = null, string? variant = null) => Call(_required_params_json(chart, variant));

        [DllImport("seraplot", EntryPoint = "sera_chart_variants_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_variants_json();
        public static string ChartVariants() => Call(_chart_variants_json());

        [DllImport("seraplot", EntryPoint = "sera_chart_themes_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_themes_json();
        public static string ChartThemes() => Call(_chart_themes_json());

        [DllImport("seraplot", EntryPoint = "sera_scenes3d_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _scenes3d_json();
        public static string Scenes3d() => Call(_scenes3d_json());

        [DllImport("seraplot", EntryPoint = "sera_docs_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _docs_json();
        public static string Docs() => Call(_docs_json());

        [DllImport("seraplot", EntryPoint = "sera_themes_list", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _themes_list();
        public static string Themes() => Call(_themes_list());

        [DllImport("seraplot", EntryPoint = "sera_set_theme", CallingConvention = CallingConvention.Cdecl)]
        private static extern void _set_theme([MarshalAs(UnmanagedType.LPUTF8Str)] string name);
        public static void SetTheme(string name) {
            _set_theme(name);
            if (LastError().Length > 0) throw SeraPlotException.Last();
        }

        [DllImport("seraplot", EntryPoint = "sera_set_bg", CallingConvention = CallingConvention.Cdecl)]
        public static extern void SetBackground([MarshalAs(UnmanagedType.LPUTF8Str)] string color);

        [DllImport("seraplot", EntryPoint = "sera_reset_bg", CallingConvention = CallingConvention.Cdecl)]
        public static extern void ResetBackground();

        [DllImport("seraplot", EntryPoint = "sera_demos_list", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _demos_list();
        public static string Demos() => Call(_demos_list());

        [DllImport("seraplot", EntryPoint = "sera_demo_code", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _demo_code([MarshalAs(UnmanagedType.LPUTF8Str)] string name, [MarshalAs(UnmanagedType.LPUTF8Str)] string? variant);
        public static string DemoCode(string name, string? variant = null) => Call(_demo_code(name, variant));

        [DllImport("seraplot", EntryPoint = "sera_chart_aliases_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_aliases_json();
        public static string ChartAliases() => Call(_chart_aliases_json());

        [DllImport("seraplot", EntryPoint = "sera_alias_add", CallingConvention = CallingConvention.Cdecl)]
        [return: MarshalAs(UnmanagedType.U1)]
        public static extern bool AliasAdd([MarshalAs(UnmanagedType.LPUTF8Str)] string method, [MarshalAs(UnmanagedType.LPUTF8Str)] string alias);

        [DllImport("seraplot", EntryPoint = "sera_alias_remove", CallingConvention = CallingConvention.Cdecl)]
        [return: MarshalAs(UnmanagedType.U1)]
        public static extern bool AliasRemove([MarshalAs(UnmanagedType.LPUTF8Str)] string method, [MarshalAs(UnmanagedType.LPUTF8Str)] string alias);

        [DllImport("seraplot", EntryPoint = "sera_alias_reset", CallingConvention = CallingConvention.Cdecl)]
        public static extern void AliasReset();

        [DllImport("seraplot", EntryPoint = "sera_alias_list", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _alias_list();
        public static string AliasList() => Call(_alias_list());

        [DllImport("seraplot", EntryPoint = "sera_alias_resolve", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _alias_resolve([MarshalAs(UnmanagedType.LPUTF8Str)] string name);
        public static string AliasResolve(string name) => Call(_alias_resolve(name));

        [DllImport("seraplot", EntryPoint = "sera_alias_save", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _alias_save([MarshalAs(UnmanagedType.LPUTF8Str)] string? path);
        public static string AliasSave(string? path = null) => Call(_alias_save(path));

        [DllImport("seraplot", EntryPoint = "sera_alias_load", CallingConvention = CallingConvention.Cdecl)]
        [return: MarshalAs(UnmanagedType.U1)]
        private static extern bool _alias_load([MarshalAs(UnmanagedType.LPUTF8Str)] string? path);
        public static bool AliasLoad(string? path = null) => _alias_load(path);

        [DllImport("seraplot", EntryPoint = "sera_alias_load_json", CallingConvention = CallingConvention.Cdecl)]
        [return: MarshalAs(UnmanagedType.U1)]
        public static extern bool AliasLoadJson([MarshalAs(UnmanagedType.LPUTF8Str)] string json);

        private static string ToPascalCase(string snake) {
            var sb = new System.Text.StringBuilder();
            foreach (var part in snake.Split('_')) {
                if (part.Length == 0) continue;
                sb.Append(char.ToUpperInvariant(part[0]));
                if (part.Length > 1) sb.Append(part.Substring(1));
            }
            return sb.ToString();
        }

        private static IReadOnlyDictionary<string, string> BuildNames() {
            var map = new Dictionary<string, string>();
            var registered = System.Text.Json.JsonSerializer.Deserialize<string[]>(List()) ?? System.Array.Empty<string>();
            foreach (var name in registered) map[ToPascalCase(name)] = name;
            var aliases = System.Text.Json.JsonSerializer.Deserialize<string[][]>(ChartAliases()) ?? System.Array.Empty<string[]>();
            foreach (var pair in aliases) if (pair.Length == 2) map[ToPascalCase(pair[0])] = pair[1];
            return map;
        }

        private static readonly Lazy<IReadOnlyDictionary<string, string>> _names = new(BuildNames);
        public static IReadOnlyDictionary<string, string> Names => _names.Value;

        public static Chart Call(string name, string json) => CallByName(Names.TryGetValue(name, out var canonical) ? canonical : name, json);

        [DllImport("seraplot", EntryPoint = "sera_chart_from_html", CallingConvention = CallingConvention.Cdecl)]
        internal static extern IntPtr ChartFromHtml([MarshalAs(UnmanagedType.LPUTF8Str)] string html);

        [DllImport("seraplot", EntryPoint = "sera_chart_html", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_html(IntPtr chart);
        internal static string ChartHtml(IntPtr chart) => Call(_chart_html(chart));

        [DllImport("seraplot", EntryPoint = "sera_chart_free", CallingConvention = CallingConvention.Cdecl)]
        internal static extern void ChartFree(IntPtr chart);

        [DllImport("seraplot", EntryPoint = "sera_chart_to_svg", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_to_svg(IntPtr chart);
        internal static string ChartToSvg(IntPtr chart) {
            var ptr = _chart_to_svg(chart);
            return ptr == IntPtr.Zero ? string.Empty : Call(ptr);
        }

        [DllImport("seraplot", EntryPoint = "sera_chart_call", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_call(IntPtr chart, [MarshalAs(UnmanagedType.LPUTF8Str)] string method, [MarshalAs(UnmanagedType.LPUTF8Str)] string argsJson);
        internal static IntPtr ChartCall(IntPtr chart, string method, string argsJson) => _chart_call(chart, method, argsJson);

        [DllImport("seraplot", EntryPoint = "sera_chart_methods_json", CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr _chart_methods_json();
        public static string ChartMethods() => Call(_chart_methods_json());

        private static IReadOnlyDictionary<string, string> BuildChartMethodNames() {
            var map = new Dictionary<string, string>();
            var methods = System.Text.Json.JsonSerializer.Deserialize<string[]>(ChartMethods()) ?? System.Array.Empty<string>();
            foreach (var name in methods) map[ToPascalCase(name)] = name;
            return map;
        }

        private static readonly Lazy<IReadOnlyDictionary<string, string>> _chartMethodNames = new(BuildChartMethodNames);
        internal static IReadOnlyDictionary<string, string> ChartMethodNames => _chartMethodNames.Value;

    }
}

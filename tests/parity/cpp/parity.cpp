#include "chart.hpp"

#include <cstdio>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

template class seraplot::ChartMethods<seraplot::Chart>;

namespace {

const std::string kChartRef = "{\"$chart\":\"";

struct Case {
    std::string id;
    std::string kind;
    std::string name;
    std::string base;
    std::string args;
};

std::vector<std::string> split(const std::string& line, char separator) {
    std::vector<std::string> parts;
    std::stringstream stream(line);
    std::string part;

    while (std::getline(stream, part, separator)) {
        parts.push_back(part);
    }

    return parts;
}

std::string quote(const std::string& value) {
    std::string out = "\"";

    for (unsigned char c : value) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (c < 0x20) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", c);
                    out += buf;
                } else {
                    out += static_cast<char>(c);
                }
        }
    }

    return out + "\"";
}

std::string resolve(std::string args, const std::map<std::string, std::string>& outputs) {
    size_t start;

    while ((start = args.find(kChartRef)) != std::string::npos) {
        size_t idStart = start + kChartRef.size();
        size_t idEnd = args.find('"', idStart);
        size_t end = args.find('}', idEnd) + 1;
        std::string id = args.substr(idStart, idEnd - idStart);

        args.replace(start, end - start, quote(outputs.at(id)));
    }

    return args;
}

std::string take(char* raw) {
    std::string out(raw ? raw : "");
    seraplot_free(raw);
    return out;
}

std::string render(const Case& item, const std::map<std::string, std::string>& outputs) {
    if (item.kind == "family") {
        return take(sera_call(item.name.c_str(), item.args.c_str()));
    }

    seraplot::Chart chart(outputs.at(item.base));
    chart.call(item.name, resolve(item.args, outputs));
    return chart.html();
}

}

int main(int argc, char** argv) {
    if (argc != 3) {
        std::cerr << "usage: parity cases.tsv results.json\n";
        return 2;
    }

    std::ifstream input(argv[1], std::ios::binary);
    std::map<std::string, std::string> outputs;
    std::map<std::string, std::string> errors;
    std::vector<std::string> order;
    std::string line;

    while (std::getline(input, line)) {
        auto fields = split(line, '\t');
        if (fields.size() != 5) continue;

        Case item{fields[0], fields[1], fields[2], fields[3], fields[4]};

        try {
            outputs[item.id] = render(item, outputs);
            order.push_back(item.id);
        } catch (const std::exception& error) {
            errors[item.id] = error.what();
        }
    }

    std::ofstream out(argv[2], std::ios::binary);
    out << "{\"language\":\"cpp\",\"manifest\":" << take(sera_call("api_manifest", "{}"));
    out << ",\"typed\":{\"expected\":0,\"missing\":[]},\"outputs\":{";

    for (size_t i = 0; i < order.size(); ++i) {
        out << (i ? "," : "") << quote(order[i]) << ":" << quote(outputs[order[i]]);
    }

    out << "},\"errors\":{";

    size_t index = 0;
    for (const auto& [id, message] : errors) {
        out << (index++ ? "," : "") << quote(id) << ":" << quote(message);
    }

    out << "}}";
    std::cout << "cpp: " << outputs.size() << " rendered, " << errors.size() << " errors\n";
    return 0;
}

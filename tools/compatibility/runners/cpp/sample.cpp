#include "chart.hpp"

#include <cstddef>
#include <cstdio>
#include <exception>
#include <filesystem>
#include <fstream>
#include <map>
#include <string>
#include <vector>

using Fields = std::vector<std::string>;
using Export = std::string (*)(seraplot::Chart&);

const std::string CASES = "cases.tsv";
const std::string OUTPUTS = "sortie \xC3\xA9t\xC3\xA9 \xE6\x9D\xB1\xE4\xBA\xAC/";

std::string quoted(const std::string& text) {
    std::string json = "\"";

    for (const char letter : text) {
        const auto code = static_cast<unsigned char>(letter);

        if (code < 0x20) {
            char escaped[7];

            std::snprintf(escaped, sizeof escaped, "\\u%04x", code);
            json += escaped;
            continue;
        }

        if (letter == '"' || letter == '\\') json += '\\';
        json += letter;
    }

    return json + '"';
}

std::string svg(seraplot::Chart& chart) { return chart.toSvg(); }

std::string info(seraplot::Chart& chart) {
    return seraplot::call_by_name("chart_info", "{\"html\":" + quoted(chart.html()) + "}");
}

const std::map<std::string, Export> EXPORTS = {
    {"@svg", svg},
    {"@info", info},
};

Fields split(const std::string& line) {
    Fields fields;
    std::size_t from = 0;

    for (std::size_t at; (at = line.find('\t', from)) != std::string::npos; from = at + 1) {
        fields.push_back(line.substr(from, at - from));
    }

    fields.push_back(line.substr(from));
    return fields;
}

void draw(const Fields& fields, const std::string& target) {
    seraplot::Chart chart(seraplot::call_by_name(fields[1], fields[2]));

    for (std::size_t at = 3; at < fields.size(); at += 2) {
        const auto found = EXPORTS.find(fields[at]);

        if (found != EXPORTS.end()) {
            seraplot::Chart(found->second(chart)).save(target);
            return;
        }

        chart.call(fields[at], fields[at + 1]);
    }

    chart.save(target);
}

int main() {
    std::ifstream cases(CASES, std::ios::binary);

    for (std::string line; std::getline(cases, line);) {
        const Fields fields = split(line);

        try {
            draw(fields, OUTPUTS + fields[0] + ".html");
        } catch (const std::exception& error) {
            std::ofstream(std::filesystem::u8path(OUTPUTS + fields[0] + ".error")) << error.what();
        }
    }

    return 0;
}

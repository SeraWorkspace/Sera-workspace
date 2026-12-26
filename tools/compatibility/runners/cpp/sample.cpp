#include "chart.hpp"

#include <cstddef>
#include <exception>
#include <filesystem>
#include <fstream>
#include <string>
#include <vector>

using Fields = std::vector<std::string>;

const std::string CASES = "cases.tsv";
const std::string OUTPUTS = "sortie \xC3\xA9t\xC3\xA9 \xE6\x9D\xB1\xE4\xBA\xAC/";
const std::string SVG = "@svg";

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
        if (fields[at] == SVG) {
            seraplot::Chart(chart.toSvg()).save(target);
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

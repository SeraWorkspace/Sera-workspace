#include "chart.hpp"

#include <chrono>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

namespace fs = std::filesystem;

using Clock = std::chrono::steady_clock;
using Milliseconds = std::chrono::duration<double, std::milli>;

std::string read(const fs::path& path) {
    std::ifstream file(path, std::ios::binary);

    return {std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>()};
}

double call(const std::string& chart, const std::string& text) {
    const auto started = Clock::now();

    seraplot::Chart built(seraplot::call_by_name(chart, text));
    built.html();

    return Milliseconds(Clock::now() - started).count();
}

void measure(const fs::path& path, int warmup, int repeat) {
    const std::string name = path.stem().string();
    const std::string chart = name.substr(0, name.find('-'));
    const std::string text = read(path);

    for (int turn = 0; turn < warmup; ++turn) {
        call(chart, text);
    }

    std::cout << '"' << name << "\":{\"call\":[";

    for (int turn = 0; turn < repeat; ++turn) {
        std::cout << (turn ? "," : "") << call(chart, text);
    }

    std::cout << "]}";
}

int main(int, char** arguments) {
    const int warmup = std::stoi(arguments[2]);
    const int repeat = std::stoi(arguments[3]);

    const char* separator = "{";

    for (const auto& entry : fs::directory_iterator(arguments[1])) {
        std::cout << separator;
        measure(entry.path(), warmup, repeat);
        separator = ",";
    }

    std::cout << "}" << std::endl;
}

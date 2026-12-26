#include "chart.hpp"

#include <cstdlib>
#include <iostream>
#include <stdexcept>
#include <string>

std::string read(const char* name) {
    const char* value = std::getenv(name);

    if (!value) throw std::runtime_error(std::string(name) + " is not set");

    return value;
}

void check() {
    const std::string version = seraplot::version();

    if (version != read("SMOKE_VERSION")) {
        throw std::runtime_error("unexpected version " + version);
    }

    seraplot::setTheme("ledger");

    seraplot::Chart chart(seraplot::call_by_name("bar", read("SMOKE_BAR")));
    chart.call("hover_unified", read("SMOKE_HOVER"));

    for (const char* mark : {"<svg", "data-sp-skin=\"ledger\"", "window.__sp_unified__"}) {
        if (chart.html().find(mark) == std::string::npos) {
            throw std::runtime_error(std::string(mark) + " is missing");
        }
    }

    std::cout << "ok " << version << std::endl;
}

int main() {
    try {
        check();
        return 0;
    } catch (const std::exception& error) {
        std::cerr << error.what() << std::endl;
        return 1;
    }
}

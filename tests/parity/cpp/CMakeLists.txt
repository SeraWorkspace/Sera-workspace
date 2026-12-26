cmake_minimum_required(VERSION 3.16)
project(seraplot_parity CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(SERAPLOT_LIB "" CACHE FILEPATH "seraplot import library or shared library")
set(SERAPLOT_GLUE "" CACHE PATH "directory holding seraplot.g.h when it is not committed")

add_executable(parity parity.cpp)

target_include_directories(parity PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}/../../../v2/cpp/include
    ${SERAPLOT_GLUE}
)

target_link_libraries(parity PRIVATE ${SERAPLOT_LIB})

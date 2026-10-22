QT += core gui widgets qml testlib
CONFIG += console c++17 testcase
CONFIG -= app_bundle
TEMPLATE = app
TARGET = workspace-tests
INCLUDEPATH += ../../app
SOURCES += tst_workspace.cpp ../../app/workspace/workspacestate.cpp
HEADERS += ../../app/workspace/workspacestate.h

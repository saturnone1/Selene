# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
QT += core gui widgets qml testlib
CONFIG += console c++17 testcase
CONFIG -= app_bundle
TEMPLATE = app
TARGET = workspace-tests
INCLUDEPATH += ../../app
SOURCES += tst_workspace.cpp ../../app/workspace/workspacestate.cpp
HEADERS += ../../app/workspace/workspacestate.h
RESOURCES += appearance.qrc

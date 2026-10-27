QT += core network testlib
QT -= gui
CONFIG += console c++17 testcase link_pkgconfig
CONFIG -= app_bundle
TEMPLATE = app
TARGET = clipboard-tests
INCLUDEPATH += ../../app ../../moonlight-common-c/moonlight-common-c/src
PKGCONFIG += sdl2 openssl
SOURCES += tst_clipboard.cpp ../../app/streaming/clipboardsync.cpp \
           ../../app/backend/identitymanager.cpp ../../app/backend/nvaddress.cpp
HEADERS += ../../app/streaming/clipboardsync.h ../../app/streaming/clipboardstate.h

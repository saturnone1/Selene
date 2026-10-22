QT += core network testlib
QT -= gui
CONFIG += console testcase c++17
CONFIG -= app_bundle
TEMPLATE = app
TARGET = localhostguard-tests
SOURCES += test_localhostguard.cpp
HEADERS += ../../app/backend/localhostguard.h

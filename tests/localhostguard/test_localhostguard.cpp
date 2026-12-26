// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include <QtTest>
#include "../../app/backend/localhostguard.h"

class LocalHostGuardTest : public QObject
{
    Q_OBJECT

private slots:
    void addressClassification_data()
    {
        QTest::addColumn<QString>("destination");
        QTest::addColumn<bool>("blocked");
        QTest::newRow("ipv4-loopback") << "127.0.0.1" << true;
        QTest::newRow("ipv4-loopback-range") << "127.10.20.30" << true;
        QTest::newRow("ipv6-loopback") << "::1" << true;
        QTest::newRow("mapped-loopback") << "::ffff:127.0.0.1" << true;
        QTest::newRow("own-lan-ip") << "192.168.0.9" << true;
        QTest::newRow("mapped-own-lan-ip") << "::ffff:192.168.0.9" << true;
        QTest::newRow("own-ipv6") << "2001:db8::9" << true;
        QTest::newRow("other-pc-same-subnet") << "192.168.0.10" << false;
        QTest::newRow("other-private-network") << "10.20.30.40" << false;
        QTest::newRow("other-ipv6") << "2001:db8::10" << false;
        QTest::newRow("empty") << "" << false;
        QTest::newRow("invalid") << "not-an-address" << false;
        QTest::newRow("ipv4-wildcard") << "0.0.0.0" << false;
        QTest::newRow("ipv6-wildcard") << "::" << false;
    }

    void addressClassification()
    {
        QFETCH(QString, destination);
        QFETCH(bool, blocked);
        const QList<QHostAddress> interfaces = {
            QHostAddress("192.168.0.9"), QHostAddress("2001:db8::9"), QHostAddress()
        };
        QCOMPARE(LocalHostGuard::isLocalAddress(QHostAddress(destination), interfaces), blocked);
    }

    void localHostNamesAndLiterals()
    {
        QVERIFY(LocalHostGuard::isLocalHost("localhost"));
        QVERIFY(LocalHostGuard::isLocalHost("LOCALHOST"));
        QVERIFY(LocalHostGuard::isLocalHost("127.0.0.1"));
        QVERIFY(LocalHostGuard::isLocalHost(" [::1] "));
        QVERIFY(!LocalHostGuard::isLocalHost(""));
        QVERIFY(!LocalHostGuard::isLocalHost("   "));
    }

    void actualLocalInterfaces()
    {
        for (const auto& address : QNetworkInterface::allAddresses()) {
            QVERIFY2(LocalHostGuard::isLocalHost(address.toString()), qPrintable(address.toString()));
        }
    }
};

QTEST_GUILESS_MAIN(LocalHostGuardTest)
#include "test_localhostguard.moc"

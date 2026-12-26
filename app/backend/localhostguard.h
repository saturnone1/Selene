// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QHostAddress>
#include <QHostInfo>
#include <QNetworkInterface>

namespace LocalHostGuard {

// Compare exact interface addresses, not subnets: other PCs on the LAN remain reachable.
inline bool isLocalAddress(const QHostAddress& address, const QList<QHostAddress>& localAddresses)
{
    if (address.isNull()) {
        return false;
    }

    if (address.isLoopback()) {
        return true;
    }

    for (const auto& localAddress : localAddresses) {
        if (!localAddress.isNull() &&
                address.isEqual(localAddress, QHostAddress::ConvertV4MappedToIPv4)) {
            return true;
        }
    }

    return false;
}

// The active host has already been discovered/contacted. Resolve aliases as well as IP literals.
inline bool isLocalHost(QString host)
{
    host = host.trimmed();
    if (host.startsWith('[') && host.endsWith(']')) {
        host = host.mid(1, host.size() - 2);
    }
    if (host.isEmpty()) {
        return false;
    }

    const auto localAddresses = QNetworkInterface::allAddresses();
    QHostAddress address;
    if (address.setAddress(host)) {
        return isLocalAddress(address, localAddresses);
    }

    const auto resolved = QHostInfo::fromName(host);
    for (const auto& resolvedAddress : resolved.addresses()) {
        if (isLocalAddress(resolvedAddress, localAddresses)) {
            return true;
        }
    }

    // An unresolved name follows the normal connection-error path; do not classify it as local.
    return false;
}

}

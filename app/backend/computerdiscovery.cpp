// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "computermanager.h"

// Host objects outlive queued polling/pairing callbacks. Registration controls
// persistence; discovery controls visibility of unregistered network candidates.
void ComputerManager::deleteHost(QSharedPointer<NvComputer> computer)
{
    QString uuid;
    {
        QWriteLocker lock(&m_Lock);
        if (m_KnownHosts.value(computer->uuid) != computer) return;
        QWriteLocker computerLock(&computer->lock);
        if (!computer->registered) return;
        uuid=computer->uuid;
        computer->registered=false;
        m_UnregisteredVersions[uuid]=++m_RegistrationRevision;
        if (computer->discoveryServices.isEmpty())
            if (auto* entry=m_PollEntries.value(uuid)) entry->interrupt();
    }
    saveHosts();
    emit hostUnregistered(uuid);
    emit computerStateChanged(computer);
}

void ComputerManager::registerHost(const QString& uuid)
{
    QSharedPointer<NvComputer> computer;
    {
        QWriteLocker lock(&m_Lock);
        computer=m_KnownHosts.value(uuid);
        if (!computer) return;
        QWriteLocker computerLock(&computer->lock);
        if(computer->registered) return;
        computer->registered=true;
    }
    saveHosts();
    emit computerStateChanged(computer);
    emit hostsChanged();
}

int ComputerManager::discoveryInterval() const
{
    return qBound(1,QSettings().value("workspace/discoveryIntervalSeconds",60).toInt(),3600);
}

void ComputerManager::configureDiscovery(bool enabled,int seconds)
{
    m_Prefs->enableMdns=enabled;
    QSettings settings;
    settings.setValue("mdns",enabled);
    settings.setValue("workspace/discoveryIntervalSeconds",qBound(1,seconds,3600));
    if (enabled) {
        if (!m_MdnsBrowser && m_PollingRef>0) startDiscovery();
        if (m_MdnsBrowser) m_MdnsBrowser->setQueryInterval(discoveryInterval()*1000);
    } else {
        delete m_MdnsBrowser;m_MdnsBrowser=nullptr;
        for(auto* pending:m_PendingResolution) delete pending;
        m_PendingResolution.clear();m_MdnsServer.reset();
        {
            QWriteLocker lock(&m_Lock);
            clearDiscoveryStateLocked();
        }
        emit hostsChanged();
    }
}

void ComputerManager::startDiscovery()
{
    if(m_MdnsBrowser) return;
    m_MdnsServer.reset(new QMdnsEngine::Server());
    m_MdnsBrowser=new QMdnsEngine::Browser(m_MdnsServer.data(),"_nvstream._tcp.local.");
    m_MdnsBrowser->setQueryInterval(discoveryInterval()*1000);
    connect(m_MdnsBrowser,&QMdnsEngine::Browser::serviceAdded,this,&ComputerManager::discoveryServiceChanged);
    connect(m_MdnsBrowser,&QMdnsEngine::Browser::serviceUpdated,this,&ComputerManager::discoveryServiceChanged);
    connect(m_MdnsBrowser,&QMdnsEngine::Browser::serviceRemoved,this,&ComputerManager::discoveryServiceRemoved);
}

void ComputerManager::refreshDiscovery()
{
    if(m_MdnsBrowser) m_MdnsBrowser->refresh();
}

void ComputerManager::discoveryServiceChanged(const QMdnsEngine::Service& service)
{
    const auto id=QString::fromUtf8(service.name()+'.'+service.type());
    for(auto* pending:m_PendingResolution) if(pending->serviceId()==id) {
        if(pending->hostname()==QString::fromUtf8(service.hostname()) && pending->port()==service.port()) return;
        m_PendingResolution.removeOne(pending);delete pending;break;
    }
    {QWriteLocker lock(&m_Lock);m_DiscoveryServices.insert(id);m_DiscoveryVersions[id]=++m_DiscoveryRevision;}
    auto* pending=new MdnsPendingComputer(m_MdnsServer,service);
    connect(pending,&MdnsPendingComputer::resolvedHost,this,&ComputerManager::handleMdnsServiceResolved);
    connect(pending,&MdnsPendingComputer::resolutionFailed,this,[this](MdnsPendingComputer* failed){
        m_PendingResolution.removeOne(failed);failed->deleteLater();
    });
    m_PendingResolution.append(pending);
}

void ComputerManager::discoveryServiceRemoved(const QMdnsEngine::Service& service)
{
    const auto id=QString::fromUtf8(service.name()+'.'+service.type());
    for(auto* pending:m_PendingResolution) if(pending->serviceId()==id) {
        m_PendingResolution.removeOne(pending);delete pending;break;
    }
    {
        QWriteLocker lock(&m_Lock);m_DiscoveryServices.remove(id);m_DiscoveryVersions.remove(id);
        for(const auto& host:std::as_const(m_KnownHosts)) {
            QWriteLocker hostLock(&host->lock);host->discoveryServices.remove(id);
            if(!host->registered && host->discoveryServices.isEmpty())
                if(auto* entry=m_PollEntries.value(host->uuid)) entry->interrupt();
        }
    }
    emit hostsChanged();
}

void ComputerManager::clearDiscoveryStateLocked()
{
    m_DiscoveryServices.clear();
    m_DiscoveryVersions.clear();
    for(const auto& host:std::as_const(m_KnownHosts)) {
        QWriteLocker hostLock(&host->lock);
        host->discoveryServices.clear();
        if(!host->registered) if(auto* entry=m_PollEntries.value(host->uuid)) entry->interrupt();
    }
}

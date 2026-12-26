// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "workspacewindow.h"
#include "workspacecontrols.h"
#include "backend/computermanager.h"
#include <QCheckBox>
#include <QComboBox>
#include <QCryptographicHash>
#include <QDialog>
#include <QHeaderView>
#include <QInputDialog>
#include <QJsonArray>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMessageBox>
#include <QPushButton>
#include <QScrollBar>
#include <QSettings>
#include <QSignalBlocker>
#include <QSpinBox>
#include <QTableWidget>
#include <QVBoxLayout>
#include <QTimer>
#include <QFormLayout>
#include <algorithm>

namespace {
QString status(const QJsonObject& host) {
    if(host["connected"].toBool()) return QObject::tr("연결 중");
    if(!host["online"].toBool()) return QObject::tr("오프라인");
    return host["paired"].toBool()?QObject::tr("연결 가능 · 페어링됨"):QObject::tr("온라인 · PIN 인증 필요");
}
bool matches(const QJsonObject& host,const QString& search,const QString& filter) {
    if(!(host["name"].toString()+" "+host["reportedName"].toString()+" "+host["address"].toString()+" "+host["id"].toString()).contains(search.trimmed(),Qt::CaseInsensitive)) return false;
    if(filter=="favorites") return host["favorite"].toBool();
    if(filter=="available") return host["online"].toBool() && host["paired"].toBool();
    if(filter=="connected") return host["connected"].toBool();
    if(filter=="unpaired") return host["online"].toBool() && !host["paired"].toBool();
    if(filter=="offline") return !host["online"].toBool();
    return true;
}
}

QListWidgetItem* WorkspaceWindow::selectedHostItem() const {
    if(m_DiscoveredHostList && m_DiscoveredHostList->currentItem()) return m_DiscoveredHostList->currentItem();
    return m_HostList?m_HostList->currentItem():nullptr;
}

QJsonArray WorkspaceWindow::hostRows() const {
    const auto favorites=QSettings().value("workspace/hostFavorites").toStringList();
    const auto active=activeHostIds();
    QHash<QString,QStringList> assignments;
    for(const auto& value:m_Draft["panes"].toArray()) {
        const auto pane=value.toObject();
        assignments[pane["host"].toString()]<<tr("화면 %1").arg(paneNumber(pane["id"].toString()));
    }
    QJsonArray rows;
    for(const auto& host:m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        auto address=host->activeAddress;
        if(address.isNull()) address=host->manualAddress.isNull()?host->localAddress:host->manualAddress;
        auto& digest=m_HostCertificateDigests[host->uuid];
        if(digest.first!=host->serverCert || digest.second.isEmpty()) {
            digest.first=host->serverCert;digest.second=QString::fromLatin1(host->serverCert.digest(QCryptographicHash::Sha256).toHex());
        }
        rows.append(QJsonObject{{"id",host->uuid},{"name",host->name},{"reportedName",host->reportedName},
            {"address",address.toString()},{"online",host->state==NvComputer::CS_ONLINE},
            {"paired",host->pairState==NvComputer::PS_PAIRED},{"registered",host->registered},
            {"favorite",favorites.contains(host->uuid)},{"connected",active.contains(host->uuid)},
            {"panes",assignments.value(host->uuid).join(", ")},{"certificate",digest.second}});
    }
    return rows;
}

void WorkspaceWindow::refreshHosts() {
    if(!m_HostSelector || !m_HostList || m_Updating) return;
    const auto selected=m_HostSelector->currentData().toString();
    const auto listed=selectedHostItem()?selectedHostItem()->data(Qt::UserRole).toString():QString();
    auto rows=hostRows();
    const auto query=m_HostSearch?m_HostSearch->text():QString();
    const auto filter=m_HostFilter?m_HostFilter->currentData().toString():QString();
    const auto signature=QJsonObject{{"rows",rows},{"query",query},{"filter",filter}};
    if(m_HostList->property("hostViewSnapshot").value<QJsonObject>()==signature) {refreshPaneLabels();return;}
    const int scroll=m_HostList->verticalScrollBar()->value();
    const int discoveryScroll=m_DiscoveredHostList?m_DiscoveredHostList->verticalScrollBar()->value():0;
    const QSignalBlocker comboBlock(m_HostSelector),listBlock(m_HostList);
    const QSignalBlocker discoveredBlock(m_DiscoveredHostList);
    m_Updating=true;
    m_HostSelector->clear();m_HostSelector->addItem(tr("대상을 선택하세요"),"");
    m_HostList->clear();if(m_DiscoveredHostList) m_DiscoveredHostList->clear();
    int candidates=0;
    // Stable partition puts favorites first without changing names/UUIDs.
    QList<QJsonObject> ordered;for(const auto& value:rows) ordered.append(value.toObject());
    std::stable_sort(ordered.begin(),ordered.end(),[](const QJsonObject& a,const QJsonObject& b){return a["favorite"].toBool()>b["favorite"].toBool();});
    for(const auto& value:ordered) {
        const auto host=value;
        const auto id=host["id"].toString(),name=host["name"].toString(),address=host["address"].toString();
        const auto label=name+" · "+(address.isEmpty()?tr("주소 확인 중"):address);
        m_HostSelector->addItem(label,id);
        if(!matches(host,query,filter)) continue;
        auto* list=host["registered"].toBool()?m_HostList:m_DiscoveredHostList;
        if(!list) continue;
        if(list==m_DiscoveredHostList) ++candidates;
        auto* item=new QListWidgetItem((host["favorite"].toBool()?QStringLiteral("★ "):QString())+name+"\n"+address+"\n"+status(host),list);
        item->setData(Qt::UserRole,id);item->setData(Qt::UserRole+1,host["online"].toBool());
        item->setData(Qt::UserRole+2,host["paired"].toBool());item->setData(Qt::UserRole+3,host["registered"].toBool());
        item->setToolTip(tr("별칭: %1\n호스트 이름: %2\n주소: %3\n상태: %4\n사용 화면: %5\n고유 ID: %6\n인증서 SHA-256: %7")
            .arg(name,host["reportedName"].toString(),address,status(host),host["panes"].toString(),id,host["certificate"].toString()));
        if(id==listed) list->setCurrentItem(item);
    }
    if(m_DiscoveryHeading) m_DiscoveryHeading->setText(tr("네트워크에서 발견 · 미등록 %1개").arg(candidates));
    if(m_DiscoveredHostList) {m_DiscoveredHostList->setVisible(candidates>0);m_DiscoveredHostList->verticalScrollBar()->setValue(discoveryScroll);}
    if(!selected.isEmpty() && m_HostSelector->findData(selected)<0) m_HostSelector->addItem(tr("등록 대상 확인 필요"),selected);
    m_HostSelector->setCurrentIndex(qMax(0,m_HostSelector->findData(selected)));
    m_HostList->verticalScrollBar()->setValue(scroll);
    m_HostList->setProperty("hostViewSnapshot",signature);
    m_HostList->setProperty("hostSnapshot",QVariant::fromValue(rows));
    m_Updating=false;refreshPaneLabels();updateUiState();
}

void WorkspaceWindow::toggleHostFavorite(const QString& uuid) {
    auto favorites=QSettings().value("workspace/hostFavorites").toStringList();
    if(favorites.contains(uuid)) favorites.removeAll(uuid);else favorites.append(uuid);
    QSettings().setValue("workspace/hostFavorites",favorites);refreshHosts();
}

void WorkspaceWindow::unregisterHost(const QString& uuid) {
    for(const auto& host:m_Manager->getComputers()) if(host->uuid==uuid) {
        if(!host->registered) {m_Status->setText(tr("아직 등록하지 않은 네트워크 발견 호스트입니다."));return;}
        QString label;{QReadLocker lock(&host->lock);label=host->name+" · "+host->activeAddress.toString();}
        if(QMessageBox::question(this,tr("호스트 등록 해제"),tr("%1\n이 호스트의 연결과 자동 재연결을 종료하고 등록 목록에서 제거할까요?\nPIN 페어링은 유지합니다. 온라인이면 네트워크 발견 목록에서 다시 등록할 수 있습니다.").arg(label),QMessageBox::Yes|QMessageBox::No,QMessageBox::No)!=QMessageBox::Yes) return;
        m_Manager->deleteHost(host);return;
    }
}

void WorkspaceWindow::showHostManager() {
    using namespace WorkspaceControls;
    QDialog dialog(this);dialog.setWindowTitle(tr("호스트 관리"));
    dialog.setObjectName("hostManagerDialog");dialog.resize(qMax(650,width()*3/4),qMax(420,height()*2/3));
    auto* box=new QVBoxLayout(&dialog);
    auto* search=new QLineEdit;search->setPlaceholderText(tr("이름·별칭·IP·고유 ID 검색"));search->setClearButtonEnabled(true);box->addWidget(search);
    auto* discovery=new QHBoxLayout;box->addLayout(discovery);
    auto* enabled=new WorkspaceCheckBox(tr("자동 네트워크 검색"));enabled->setChecked(StreamingPreferences::get()->enableMdns);discovery->addWidget(enabled);
    discovery->addWidget(new QLabel(tr("검색 주기")));
    auto* interval=new QSpinBox;interval->setRange(1,3600);interval->setValue(m_Manager->discoveryInterval());interval->setSuffix(tr(" 초"));interval->setKeyboardTracking(false);discovery->addWidget(interval);
    auto* scan=button(tr("지금 검색"),discovery,[this]{m_Manager->refreshDiscovery();});scan->setEnabled(enabled->isChecked());
    auto* advanced=disclosure(tr("검색·연결 고급 시간 설정"),box);
    auto* timing=new QFormLayout;advanced->addLayout(timing);
    auto timingOption=[timing](const QString& label,const QString& key,int fallback,int minimum,int maximum,const QString& suffix){
        auto* control=new QSpinBox;control->setRange(minimum,maximum);control->setSuffix(suffix);control->setValue(QSettings().value(key,fallback).toInt());control->setKeyboardTracking(false);
        timing->addRow(label,control);QObject::connect(control,QOverload<int>::of(&QSpinBox::valueChanged),control,[key](int value){QSettings().setValue(key,value);});
    };
    timingOption(tr("주소 확인 제한 시간"),"workspace/discoveryTimeoutMs",2000,200,30000,tr(" ms"));
    timingOption(tr("주소 확인 추가 재시도"),"workspace/discoveryRetries",10,0,30,tr(" 회"));
    timingOption(tr("호스트 준비 오류 재시도 간격"),"workspace/discoveryRetryMs",5000,0,60000,tr(" ms"));
    timingOption(tr("연결 프로세스 종료 유예"),"workspace/processStopTimeoutMs",5000,100,60000,tr(" ms"));
    auto configure=[this,enabled,interval,scan]{m_Manager->configureDiscovery(enabled->isChecked(),interval->value());scan->setEnabled(enabled->isChecked());};
    connect(enabled,&QCheckBox::toggled,&dialog,configure);connect(interval,QOverload<int>::of(&QSpinBox::valueChanged),&dialog,configure);
    auto* table=new QTableWidget(0,6);table->setObjectName("hostTable");table->setHorizontalHeaderLabels({tr("즐겨찾기"),tr("별칭 / 이름"),tr("실제 호스트 이름"),tr("IP / 포트"),tr("상태"),tr("사용 화면")});
    table->setSelectionBehavior(QAbstractItemView::SelectRows);table->setSelectionMode(QAbstractItemView::SingleSelection);table->setEditTriggers(QAbstractItemView::NoEditTriggers);table->verticalHeader()->hide();table->horizontalHeader()->setStretchLastSection(true);box->addWidget(table,1);
    auto refresh=[this,table,search] {
        const QString selected=table->currentRow()>=0?table->item(table->currentRow(),0)->data(Qt::UserRole).toString():QString();
        const int scroll=table->verticalScrollBar()->value();const QSignalBlocker blocker(table);
        QList<QJsonObject> desired;QSet<QString> ids;
        for(const auto& value:hostRows()) {const auto host=value.toObject();if(matches(host,search->text(),"all")){desired.append(host);ids.insert(host["id"].toString());}}
        for(int row=table->rowCount()-1;row>=0;--row) if(!ids.contains(table->item(row,0)->data(Qt::UserRole).toString()))table->removeRow(row);
        for(int row=0;row<desired.size();++row) {
            const auto host=desired[row];const auto id=host["id"].toString();
            int existing=row;
            while(existing<table->rowCount() && table->item(existing,0)->data(Qt::UserRole).toString()!=id)++existing;
            bool changed=false;
            if(existing==table->rowCount()) {table->insertRow(row);changed=true;}
            else if(existing!=row) {
                QList<QTableWidgetItem*> items;for(int col=0;col<table->columnCount();++col)items.append(table->takeItem(existing,col));
                table->removeRow(existing);table->insertRow(row);
                for(int col=0;col<items.size();++col)table->setItem(row,col,items[col]);
            }
            const QStringList values{host["favorite"].toBool()?QStringLiteral("★"):QStringLiteral("☆"),host["name"].toString(),host["reportedName"].toString(),host["address"].toString(),(host["registered"].toBool()?tr("등록됨 · "):tr("발견됨 · "))+status(host),host["panes"].toString()};
            for(int col=0;col<values.size();++col) {
                auto* item=table->item(row,col);
                if(!item){item=new QTableWidgetItem;item->setData(Qt::UserRole,id);item->setToolTip(id);table->setItem(row,col,item);}
                if(item->text()!=values[col]){item->setText(values[col]);changed=true;}
            }
            if(changed)table->resizeRowToContents(row);
            if(host["id"].toString()==selected) table->selectRow(row);
        }
        table->verticalScrollBar()->setValue(scroll);
    };
    connect(search,&QLineEdit::textChanged,&dialog,refresh);
    auto* refreshTimer=new QTimer(&dialog);refreshTimer->setSingleShot(true);
    connect(refreshTimer,&QTimer::timeout,&dialog,refresh);
    auto schedule=[refreshTimer]{if(!refreshTimer->isActive())refreshTimer->start(0);};
    connect(m_Manager,&ComputerManager::computerStateChanged,&dialog,schedule);
    connect(m_Manager,&ComputerManager::hostsChanged,&dialog,schedule);
    auto selected=[table]{return table->currentRow()<0?QString():table->item(table->currentRow(),0)->data(Qt::UserRole).toString();};
    auto* actions=new QHBoxLayout;box->addLayout(actions);
    auto* secondaryActions=new QHBoxLayout;box->addLayout(secondaryActions);
    button(tr("선택 화면에 연결"),actions,[this,&dialog,selected]{const auto id=selected();if(!id.isEmpty()){dialog.accept();connectHost(id);}});
    button(tr("PIN 페어링"),actions,[this,&dialog,selected]{const auto id=selected();if(!id.isEmpty()){dialog.accept();pairHost(id);}});
    button(tr("즐겨찾기"),actions,[this,selected,refresh]{const auto id=selected();if(!id.isEmpty()){toggleHostFavorite(id);refresh();}});
    button(tr("별칭 변경"),secondaryActions,[this,&dialog,selected,refresh]{const auto id=selected();for(const auto& host:m_Manager->getComputers())if(host->uuid==id){QString current;{QReadLocker lock(&host->lock);current=host->name;}bool ok;const auto name=QInputDialog::getText(&dialog,tr("별칭 변경"),tr("표시할 별칭"),QLineEdit::Normal,current,&ok);if(ok&&!name.trimmed().isEmpty())m_Manager->renameHost(host,name.trimmed());refresh();break;}});
    button(tr("등록 해제"),secondaryActions,[this,selected,refresh]{const auto id=selected();if(!id.isEmpty()){unregisterHost(id);refresh();}});
    button(tr("닫기"),secondaryActions,[&dialog]{dialog.accept();});
    refresh();table->resizeColumnsToContents();dialog.exec();
}

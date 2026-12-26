// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include "backend/computermanager.h"
#include "cli/startstream.h"
#include "streaming/session.h"
#include <QCoreApplication>
#include <QDebug>
#include <QPointer>
#include <QQuickWindow>
#include <QTimer>

// Embedded streams reuse the native launch/session backend without creating a
// QML engine, legacy navigation tree, dialogs, or a second management window.
class WorkspaceStreamLauncher : public QObject {
public:
    WorkspaceStreamLauncher(const QString& host,const QString& app,StreamingPreferences* prefs,QObject* parent)
        :QObject(parent),m_Manager(prefs),m_Launcher(host,app,prefs) {
        connect(&m_Launcher,&CliStartStream::Launcher::failed,this,[this](const QString& error){fail(error);});
        connect(&m_Launcher,&CliStartStream::Launcher::appQuitRequired,this,[this](const QString&){fail(tr("호스트에서 다른 앱이 실행 중입니다. 호스트 관리에서 확인해 주세요."));});
        connect(&m_Launcher,&CliStartStream::Launcher::sessionCreated,this,[this](const QString&,Session* session){
            connect(session,&Session::displayLaunchError,this,[this](const QString& error){m_Error=error;qCritical().noquote()<<"Workspace error:"<<error;});
            connect(session,&Session::stageFailed,this,[this](const QString& stage,int code,const QString&){m_Error=tr("%1 연결 실패 (코드 %2)").arg(stage).arg(code);qCritical().noquote()<<"Workspace error:"<<m_Error;});
            connect(session,&Session::sessionFinished,this,[this,session](int){session->deleteLater();QCoreApplication::exit(m_Error.isEmpty()?0:1);});
            QTimer::singleShot(0,this,[this,session]{
                if(!session->initialize(&m_Window)) {
                    session->deleteLater();fail(m_Error.isEmpty()?tr("스트리밍 초기화에 실패했습니다."):m_Error);return;
                }
                session->start();
            });
        });
        QTimer::singleShot(0,this,[this]{m_Launcher.execute(&m_Manager);});
    }
private:
    void fail(const QString& error){qCritical().noquote()<<"Workspace error:"<<error;QCoreApplication::exit(1);}
    ComputerManager m_Manager;
    CliStartStream::Launcher m_Launcher;
    QQuickWindow m_Window;
    QString m_Error;
};

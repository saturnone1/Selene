// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once
#include "workspacestate.h"
#include "workspaceresponsive.h"
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QGridLayout>
#include <QInputDialog>
#include <QLabel>
#include <QSignalBlocker>
#include <QSlider>
#include <QSpinBox>
#include <QVBoxLayout>
#include <functional>
#include <cmath>

namespace WorkspaceControls {
class BitrateBox : public ScrollSafeControl<QDoubleSpinBox> {
  protected:
    QString textFromValue(double value) const override {
        auto text = QDoubleSpinBox::textFromValue(value);
        const QString decimal = locale().decimalPoint();
        if (text.contains(decimal)) {
            while (text.endsWith('0'))
                text.chop(1);
            if (text.endsWith(decimal))
                text.chop(decimal.size());
        }
        return text;
    }
};
inline QPushButton* button(const QString& text, QBoxLayout* layout, const std::function<void()>& action) {
    auto* b = new WorkspaceButton(text);
    layout->addWidget(b);
    QObject::connect(b, &QPushButton::clicked, b, action);
    return b;
}

struct Footer {
    QWidget* widget;
    WorkspaceStatusLabel* status;
    QPushButton* cancel;
    QPushButton* apply;
};

inline Footer footer(const QString& message, const QString& cancelText, const QString& applyText,
                     const std::function<void()>& cancel, const std::function<void()>& apply) {
    Footer result{new QWidget, new WorkspaceStatusLabel(message), new QPushButton(cancelText), new QPushButton(applyText)};
    result.widget->setObjectName("footer");
    result.widget->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    auto* row = new QHBoxLayout(result.widget);
    row->setContentsMargins(16, 10, 16, 10);
    result.status->setObjectName("muted");
    row->addWidget(result.status, 1);
    row->addWidget(result.cancel);
    row->addWidget(result.apply);
    result.apply->setObjectName("primary");
    QObject::connect(result.cancel, &QPushButton::clicked, result.cancel, cancel);
    QObject::connect(result.apply, &QPushButton::clicked, result.apply, apply);
    return result;
}
inline QLabel* note(const QString& text) {
    auto* label = new QLabel(text);
    label->setTextFormat(Qt::PlainText);
    label->setWordWrap(true);
    label->setMinimumWidth(0);
    label->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
    label->setObjectName("muted");
    return label;
}
inline QVBoxLayout* disclosure(const QString& title, QBoxLayout* outer, bool expanded = false,
                        const std::function<void(bool)>& changed = {}) {
    auto* toggle = new WorkspaceButton((expanded ? QStringLiteral("▾  ") : QStringLiteral("▸  ")) + title);
    toggle->setAccessibleName(title);
    toggle->setCheckable(true);
    toggle->setChecked(expanded);
    toggle->setObjectName("disclosure");
    outer->addWidget(toggle);
    auto* content = new QWidget;
    auto* box = new QVBoxLayout(content);
    box->setContentsMargins(0, 6, 0, 6);
    box->setSpacing(8);
    outer->addWidget(content);
    content->setVisible(expanded);
    QObject::connect(toggle, &QPushButton::toggled, content, [toggle, content, changed, title](bool open) {
        toggle->setText((open ? QStringLiteral("▾  ") : QStringLiteral("▸  ")) + title);
        content->setVisible(open);
        if (changed)
            changed(open);
    });
    return box;
}
inline QString shortLabel(const QString& key) {
    if (key == "resolution")
        return QStringLiteral("요청 해상도");
    if (key == "video-codec")
        return QStringLiteral("영상 코덱");
    if (key == "video-decoder")
        return QStringLiteral("영상 디코더");
    if (key == "bitrate")
        return QStringLiteral("비트레이트");
    if (key == "packet-size")
        return QStringLiteral("네트워크 패킷 크기");
    return WorkspaceState::optionLabel(key);
}

// Controls keep the file format in protocol units, while presenting choices,
// switches and Mbps to the user. The existing defaults/override model is retained.
class OptionControl : public QWidget {
  public:
    OptionControl(const QString& key, const QString& value, bool global, bool inherited,
                  const std::function<void()>& changed)
        : m_Key(key), m_Changed(changed) {
        auto* box = new QVBoxLayout(this);
        box->setContentsMargins(0, 4, 0, 7);
        box->setSpacing(5);
        auto* heading = new QVBoxLayout;
        heading->setSpacing(2);
        auto* label = new QLabel(shortLabel(key));
        label->setWordWrap(true);
        label->setMinimumWidth(0);
        label->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
        heading->addWidget(label);
        if (!global) {
            m_Inherit = new WorkspaceCheckBox(tr("공통값 사용"));
            m_Inherit->setChecked(inherited);
            m_Inherit->setAccessibleName(shortLabel(key) + tr(" 공통값 사용"));
            heading->addWidget(m_Inherit);
        }
        box->addLayout(heading);
        m_Field = new QWidget;
        auto* field = new QVBoxLayout(m_Field);
        field->setContentsMargins(0, 0, 0, 0);
        field->setSpacing(5);
        if (key == "resolution" || key == "fps" || key == "video-codec" || key == "video-decoder") {
            m_Combo = new WorkspaceComboBox;
            if (key == "resolution") {
                for (const auto& resolution :
                     QStringList{"1280x720", "1920x1080", "2560x1440", "3440x1440", "3840x2160"}) {
                    const auto dimensions = resolution.split('x');
                    m_Combo->addItem(dimensions[0] + QStringLiteral(" × ") + dimensions[1], resolution);
                }
            } else if (key == "fps") {
                for (const int fps : {15, 24, 25, 30, 50, 60, 90, 120, 144, 165, 240, 360, 480})
                    m_Combo->addItem(tr("%1 FPS").arg(fps), QString::number(fps));
            } else if (key == "video-codec") {
                m_Combo->addItem(tr("자동 선택"), "auto");
                m_Combo->addItem(tr("H.264 · 호환성 우선"), "H.264");
                m_Combo->addItem(tr("HEVC · 압축 효율 우선"), "HEVC");
                m_Combo->addItem(tr("AV1"), "AV1");
            } else {
                m_Combo->addItem(tr("자동 선택 (권장)"), "auto");
                m_Combo->addItem(tr("하드웨어 디코딩"), "hardware");
                m_Combo->addItem(tr("소프트웨어 디코딩"), "software");
            }
            if (m_Combo->findData(value) < 0)
                m_Combo->addItem(key == "fps" ? tr("%1 FPS").arg(value) : value, value);
            m_Combo->setCurrentIndex(m_Combo->findData(value));
            m_Last = value;
            if (key == "resolution" || key == "fps")
                m_Combo->addItem(tr("사용자 지정…"), "custom");
            field->addWidget(m_Combo);
            m_Combo->setAccessibleName(shortLabel(key));
            QObject::connect(m_Combo, QOverload<int>::of(&QComboBox::activated), this, [this](int index) {
                if (m_Combo->itemData(index).toString() == "custom") {
                    QString selected;
                    if (m_Key == "fps") {
                        bool ok = false;
                        const int fps = QInputDialog::getInt(this, tr("사용자 지정 FPS"), tr("초당 프레임 수"),
                                                             m_Last.toInt(), 10, 480, 1, &ok);
                        if (ok)
                            selected = QString::number(fps);
                    } else {
                        QDialog dialog(this);
                        dialog.setWindowTitle(tr("사용자 지정 해상도"));
                        auto* layout = new QVBoxLayout(&dialog);
                        auto* form = new QFormLayout;
                        const auto size = m_Last.split('x');
                        auto* width = new ScrollSafeControl<QSpinBox>;
                        auto* height = new ScrollSafeControl<QSpinBox>;
                        for (auto* spin : {width, height}) {
                            spin->setRange(10, 65534);
                            spin->setSingleStep(2);
                        }
                        width->setValue(size.value(0).toInt());
                        height->setValue(size.value(1).toInt());
                        form->addRow(tr("가로 (px)"), width);
                        form->addRow(tr("세로 (px)"), height);
                        layout->addLayout(form);
                        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
                        layout->addWidget(buttons);
                        QObject::connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
                        QObject::connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
                        if (dialog.exec() == QDialog::Accepted)
                            selected = QString("%1x%2").arg(width->value()).arg(height->value());
                    }
                    if (selected.isEmpty()) {
                        m_Combo->setCurrentIndex(m_Combo->findData(m_Last));
                        return;
                    }
                    if (m_Combo->findData(selected) < 0)
                        m_Combo->insertItem(m_Combo->count() - 1, selected, selected);
                    m_Combo->setCurrentIndex(m_Combo->findData(selected));
                }
                m_Last = m_Combo->currentData().toString();
                m_Changed();
            });
        } else if (key == "bitrate") {
            m_Bitrate = new BitrateBox;
            m_Bitrate->setButtonSymbols(QAbstractSpinBox::NoButtons);
            m_Bitrate->setRange(0.5, 500);
            m_Bitrate->setDecimals(3);
            m_Bitrate->setSingleStep(1);
            m_Bitrate->setSuffix(tr(" Mbps"));
            m_Bitrate->setValue(value.toDouble() / 1000.0);
            m_Bitrate->setAccessibleName(tr("비트레이트 Mbps"));
            auto position = [](double kbps) {
                return qRound(std::log(qBound(500.0, kbps, 500000.0) / 500.0) / std::log(1000.0) * 1000.0);
            };
            auto* slider = new ScrollSafeControl<QSlider>(Qt::Horizontal);
            slider->setRange(0, 1000);
            slider->setSingleStep(5);
            slider->setValue(position(value.toDouble()));
            slider->setAccessibleName(tr("비트레이트 조절"));
            field->addWidget(m_Bitrate);
            field->addWidget(slider);
            auto* presets = new QGridLayout;
            int index = 0;
            for (const int mbps : {5, 10, 20, 50}) {
                auto* preset = new WorkspaceButton(tr("%1 Mbps").arg(mbps));
                presets->addWidget(preset, index / 2, index % 2);
                QObject::connect(preset, &QPushButton::clicked, this, [this, mbps] { m_Bitrate->setValue(mbps); });
                ++index;
            }
            field->addLayout(presets);
            QObject::connect(slider, &QSlider::valueChanged, this, [this](int position) {
                m_Bitrate->setValue(qRound(500.0 * std::pow(1000.0, position / 1000.0) / 100.0) / 10.0);
            });
            QObject::connect(m_Bitrate, QOverload<double>::of(&QDoubleSpinBox::valueChanged), this,
                             [this, slider, position](double mbps) {
                                 QSignalBlocker block(slider);
                                 slider->setValue(position(mbps * 1000));
                                 m_Changed();
                             });
        } else if (key == "packet-size") {
            m_Packet = new WorkspaceComboBox;
            m_Packet->addItem(tr("자동 (권장)"), "0");
            for (const auto& size : QStringList{"1024", "1200", "1280", "1392"})
                m_Packet->addItem(size + tr(" 바이트"), size);
            if (m_Packet->findData(value) < 0)
                m_Packet->addItem(value + tr(" 바이트"), value);
            m_Packet->setCurrentIndex(m_Packet->findData(value));
            m_Last = value;
            m_Packet->addItem(tr("사용자 지정…"), "custom");
            field->addWidget(m_Packet);
            QObject::connect(m_Packet, QOverload<int>::of(&QComboBox::activated), this, [this] {
                if (m_Packet->currentData().toString() == "custom") {
                    bool ok;
                    const int size = QInputDialog::getInt(this, tr("패킷 크기"), tr("바이트"),
                                                          qMax(1024, m_Last.toInt()), 1024, 1392, 1, &ok);
                    if (!ok) {
                        m_Packet->setCurrentIndex(m_Packet->findData(m_Last));
                        return;
                    }
                    const auto value = QString::number(size);
                    if (m_Packet->findData(value) < 0)
                        m_Packet->insertItem(m_Packet->count() - 1, value + tr(" 바이트"), value);
                    m_Packet->setCurrentIndex(m_Packet->findData(value));
                }
                m_Last = m_Packet->currentData().toString();
                m_Changed();
            });
        } else {
            m_Toggle = new WorkspaceCheckBox(tr("사용"));
            m_Toggle->setChecked(value == "true");
            m_Toggle->setAccessibleName(shortLabel(key));
            field->addWidget(m_Toggle);
            QObject::connect(m_Toggle, &QCheckBox::toggled, this, [this] { m_Changed(); });
        }
        box->addWidget(m_Field);
        m_Field->setEnabled(!inherited || global);
        if (m_Inherit)
            QObject::connect(m_Inherit, &QCheckBox::toggled, this, [this](bool inherit) {
                m_Field->setEnabled(!inherit);
                m_Changed();
            });
    }
    bool inherited() const { return m_Inherit && m_Inherit->isChecked(); }
    void setInheritedValue(const QString& value) {
        if (!inherited() || this->value() == value)
            return;
        // Update in place: rebuilding here would delete the checkbox while
        // its toggled signal is still on the stack.
        if (m_Combo || m_Packet) {
            auto* combo = m_Combo ? m_Combo : m_Packet;
            const QSignalBlocker block(combo);
            if (combo->findData(value) < 0)
                combo->insertItem(qMax(0, combo->count() - 1),
                                  m_Key == "fps" ? tr("%1 FPS").arg(value) : value, value);
            combo->setCurrentIndex(combo->findData(value));
            m_Last = value;
        } else if (m_Bitrate) {
            const QSignalBlocker block(m_Bitrate);
            m_Bitrate->setValue(value.toDouble() / 1000.0);
            if (auto* slider = findChild<QSlider*>()) {
                const QSignalBlocker sliderBlock(slider);
                slider->setValue(qRound(std::log(qBound(500.0, value.toDouble(), 500000.0) / 500.0) /
                                       std::log(1000.0) * 1000.0));
            }
        } else if (m_Toggle) {
            const QSignalBlocker block(m_Toggle);
            m_Toggle->setChecked(value == "true");
        }
    }
    QString value() const {
        if (m_Combo)
            return m_Combo->currentData().toString();
        if (m_Bitrate)
            return QString::number(qRound(m_Bitrate->value() * 1000));
        if (m_Packet)
            return m_Packet->currentData().toString();
        return m_Toggle->isChecked() ? "true" : "false";
    }

  private:
    QString m_Key, m_Last;
    std::function<void()> m_Changed;
    QWidget* m_Field;
    QCheckBox* m_Inherit = nullptr;
    QComboBox* m_Combo = nullptr;
    QComboBox* m_Packet = nullptr;
    QDoubleSpinBox* m_Bitrate = nullptr;
    QCheckBox* m_Toggle = nullptr;
};
} // namespace

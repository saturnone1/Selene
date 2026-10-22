#pragma once

#include <QWheelEvent>

// Scroll the enclosing settings page. Values change only through an explicit
// click, keyboard action, or an open combo popup, never by hovering and scrolling.
template <typename Control> class ScrollSafeControl : public Control {
  public:
    using Control::Control;

  protected:
    void wheelEvent(QWheelEvent* event) override { event->ignore(); }
};

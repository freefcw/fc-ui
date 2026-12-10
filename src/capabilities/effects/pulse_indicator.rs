use gpui::*;
use std::time::Duration;

const PULSE_DISC_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="black"/></svg>"#;

#[derive(IntoElement)]
pub struct PulseIndicator {
    base: Stateful<Div>,
    color: Hsla,
    dot_size: Pixels,
    speed: Duration,
}

impl PulseIndicator {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: div().id(id.into()),
            color: hsla(142.0 / 360.0, 0.71, 0.45, 1.0),
            dot_size: px(8.0),
            speed: Duration::from_secs(2),
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.dot_size = size;
        self
    }

    pub fn speed(mut self, speed: Duration) -> Self {
        self.speed = speed;
        self
    }
}

impl RenderOnce for PulseIndicator {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color;
        let dot = self.dot_size;
        let ring_max = dot * 2.5;
        let speed = self.speed;

        self.base
            .flex()
            .items_center()
            .justify_center()
            .size(ring_max)
            .child(
                svg()
                    .absolute()
                    .size(ring_max)
                    .data(PULSE_DISC_SVG)
                    .text_color(color)
                    .with_timed_transformation(
                        TimedTransformation::new(speed)
                            .from(Transformation::scale(size(0.4, 0.4)).with_alpha(0.6))
                            .to(Transformation::scale(size(1.0, 1.0)).with_alpha(0.0))
                            .with_scale_easing(Easing::EaseOutQuint),
                    ),
            )
            .child(div().absolute().rounded_full().bg(color).size(dot))
    }
}

impl Styled for PulseIndicator {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for PulseIndicator {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for PulseIndicator {}

impl ParentElement for PulseIndicator {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements)
    }
}

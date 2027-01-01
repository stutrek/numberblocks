//! How the toolbar is laid out for the screen: the full bar, or the
//! compact phone layout.

use super::*;

/// How the controls are laid out for this screen: the full toolbar, or the
/// compact phone layout. `NB_COMPACT=1` (or `0`) forces it either way.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct ScreenLayout {
    pub compact: bool,
    /// Size of Jump, Left and Right.
    pub big: f32,
    /// Size of the other buttons.
    pub small: f32,
    /// Whether to show the level's name, hint and moving tip. Always on in
    /// the full layout; in the compact one, only as a level starts.
    pub details: bool,
}

impl Default for ScreenLayout {
    fn default() -> Self {
        Self::for_size(Vec2::new(1280.0, 720.0), None)
    }
}

impl ScreenLayout {
    /// The layout for a window `size` logical px, `forced` compact or not.
    pub fn for_size(size: Vec2, forced: Option<bool>) -> Self {
        let short = size.min_element();
        let compact = forced.unwrap_or(short < COMPACT_BELOW);
        if !compact {
            return Self {
                compact,
                big: BIG,
                small: SMALL,
                details: true,
            };
        }
        let big = (short * 0.22).clamp(64.0, 96.0);
        Self {
            compact,
            big,
            small: (big * 0.75).clamp(50.0, 72.0),
            details: true,
        }
    }

    /// How much of the bottom of the window the controls take from the game.
    pub fn reserved_bottom(&self) -> f32 {
        if self.compact { 0.0 } else { TOOLBAR_H }
    }

    /// How wide a strip at each side the compact buttons stand in.
    pub fn side_margin(&self) -> f32 {
        if self.compact {
            2.0 * GUTTER + self.big
        } else {
            0.0
        }
    }

    fn size_of(&self, a: Action) -> f32 {
        match a {
            Action::Jump | Action::Left | Action::Right => self.big,
            _ => self.small,
        }
    }

    /// A button's colour while pressed.
    pub(super) fn held_bg(&self) -> Color {
        if self.compact {
            Color::WHITE.with_alpha(0.9)
        } else {
            Color::srgb(0.86, 0.87, 0.89)
        }
    }

    /// A button's colour when not pressed: see-through over the game when
    /// compact.
    pub(super) fn button_bg(&self) -> Color {
        Color::WHITE.with_alpha(if self.compact { 0.55 } else { 1.0 })
    }
}

/// Picks the layout from the window size each frame, and times the compact
/// chip's introduction of each level.
pub fn measure_screen(
    window: Single<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    game: Res<Game>,
    menu: Res<MenuOpen>,
    mut layout: ResMut<ScreenLayout>,
    mut level: Local<Option<usize>>,
    mut shown_for: Local<f32>,
    mut forced: Local<Option<Option<bool>>>,
) {
    let forced = *forced.get_or_insert_with(|| std::env::var("NB_COMPACT").ok().map(|v| v != "0"));
    // Every level start, or return from the menu, brings the intro back.
    if menu.0 || *level != Some(game.index) {
        *level = Some(game.index);
        *shown_for = 0.0;
    } else {
        *shown_for += time.delta_secs();
    }
    let mut next = ScreenLayout::for_size(window.size(), forced);
    next.details = !next.compact || *shown_for < INTRO_SECS;
    if *layout != next {
        *layout = next;
    }
}

/// The toolbar's containers, for restyling when the layout changes.
#[derive(Resource)]
pub struct ToolbarParts {
    pub(super) bar: Entity,
    pub(super) actions: Entity,
    pub(super) info: Entity,
}

pub(super) fn bar_node(l: &ScreenLayout) -> Node {
    let base = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        bottom: px(0),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(14),
        ..default()
    };
    if l.compact {
        // The whole screen, so the buttons and chip can sit in its corners.
        Node { top: px(0), ..base }
    } else {
        Node {
            height: px(TOOLBAR_H),
            padding: UiRect::horizontal(px(PAD)),
            border: UiRect::top(px(TURF_H)),
            ..base
        }
    }
}

pub(super) fn actions_node(l: &ScreenLayout) -> Node {
    if l.compact {
        // A column up the left edge, starting just above Jump.
        Node {
            position_type: PositionType::Absolute,
            left: px(GUTTER + (l.big - l.small) / 2.0),
            bottom: px(GUTTER + l.big + 12.0),
            flex_direction: FlexDirection::ColumnReverse,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        }
    } else {
        Node {
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        }
    }
}

pub(super) fn info_node(l: &ScreenLayout) -> Node {
    let base = Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(14),
        overflow: Overflow::clip(),
        ..default()
    };
    if l.compact {
        // A chip in the top-left corner, clear of the X in the top-right.
        Node {
            position_type: PositionType::Absolute,
            left: px(GUTTER),
            top: px(GUTTER),
            max_width: percent(50),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(14)),
            ..base
        }
    } else {
        Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_width: px(0),
            height: percent(100),
            ..base
        }
    }
}

/// Lays the toolbar out for the screen when the layout changes, and shows or
/// hides the compact chip's name and hint.
pub fn apply_layout(
    layout: Res<ScreenLayout>,
    parts: Res<ToolbarParts>,
    buttons: Query<(Entity, &ToolButton)>,
    ring: Single<Entity, With<RayRing>>,
    texts: Query<(Entity, &HudText)>,
    mut nodes: Query<&mut Node>,
    mut colors: Query<&mut BackgroundColor>,
    mut shadows: Query<&mut BoxShadow>,
) {
    if !layout.is_changed() {
        return;
    }
    let l = *layout;
    if let Ok(mut n) = nodes.get_mut(parts.bar) {
        *n = bar_node(&l);
    }
    if let Ok(mut n) = nodes.get_mut(parts.actions) {
        *n = actions_node(&l);
    }
    if let Ok(mut n) = nodes.get_mut(parts.info) {
        *n = info_node(&l);
    }
    if let Ok(mut c) = colors.get_mut(parts.bar) {
        c.0 = if l.compact { Color::NONE } else { PANEL };
    }
    if let Ok(mut c) = colors.get_mut(parts.info) {
        c.0 = if l.compact {
            PANEL.with_alpha(0.85)
        } else {
            Color::NONE
        };
    }
    for (e, b) in &buttons {
        let size = l.size_of(b.action);
        // A see-through button can't stand on a solid edge.
        if let Ok(mut s) = shadows.get_mut(e) {
            *s = if l.compact {
                BoxShadow::default()
            } else {
                raised(darker(ring_color(b.action), 0.72))
            };
        }
        if let Ok(mut n) = nodes.get_mut(e) {
            n.width = px(size);
            n.height = px(size);
            n.border_radius = BorderRadius::all(px(size / 2.0));
            // Compact: Jump and the arrows go to the bottom corners. The
            // action buttons are placed by their column.
            let corner = |left: Option<f32>, right: Option<f32>| {
                (
                    PositionType::Absolute,
                    left.map_or(Val::Auto, px),
                    right.map_or(Val::Auto, px),
                    px(GUTTER),
                )
            };
            let (position_type, left, right, bottom) = match (l.compact, b.action) {
                (true, Action::Jump) => corner(Some(GUTTER), None),
                (true, Action::Right) => corner(None, Some(GUTTER)),
                (true, Action::Left) => corner(None, Some(GUTTER + l.big + 14.0)),
                _ => (PositionType::Relative, Val::Auto, Val::Auto, Val::Auto),
            };
            n.position_type = position_type;
            n.left = left;
            n.right = right;
            n.bottom = bottom;
        }
        if let Ok(mut n) = nodes.get_mut(b.icon) {
            n.width = px(size * 0.62);
            n.height = px(size * 0.62);
        }
    }
    if let Ok(mut n) = nodes.get_mut(*ring) {
        n.width = px(l.small);
        n.height = px(l.small);
    }
    for (e, t) in &texts {
        let show = match t {
            HudText::Title => l.details,
            // See `update_team`.
            HudText::Hint => continue,
            HudText::Pieces => true,
        };
        if let Ok(mut n) = nodes.get_mut(e) {
            n.display = if show { Display::Flex } else { Display::None };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_get_the_compact_layout() {
        // iPhone in Safari, landscape and portrait.
        for size in [Vec2::new(844.0, 390.0), Vec2::new(390.0, 844.0)] {
            let l = ScreenLayout::for_size(size, None);
            assert!(l.compact, "{size}");
            assert_eq!(l.reserved_bottom(), 0.0);
            assert!(l.big >= 64.0 && l.small >= 50.0, "buttons too small: {l:?}");
        }
        // iPad and a laptop keep the toolbar.
        for size in [Vec2::new(1024.0, 768.0), Vec2::new(1280.0, 720.0)] {
            let l = ScreenLayout::for_size(size, None);
            assert!(!l.compact, "{size}");
            assert_eq!(l.reserved_bottom(), TOOLBAR_H);
        }
        assert!(ScreenLayout::for_size(Vec2::new(1280.0, 720.0), Some(true)).compact);
        assert!(!ScreenLayout::for_size(Vec2::new(844.0, 390.0), Some(false)).compact);
    }
}

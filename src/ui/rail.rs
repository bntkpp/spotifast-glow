//! The narrow column of icons at the window's left edge: the pages, the
//! library's switch, and the account.

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Page};
use crate::theme::{self, Icon, Palette};

/// The column's width, which every other panel starts after.
pub const WIDTH: f32 = 64.0;
const BUTTON: f32 = 40.0;
const LOGO: f32 = 36.0;

/// How a button stands out from its neighbours.
#[derive(Clone, Copy, Default)]
struct Look {
    /// The page on screen: a mark at the window's edge.
    current: bool,
    /// A panel that is open: a filled button.
    open: bool,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let top = 12
        + theme::titlebar_inset(ui.ctx()) as i8
        + super::linux_left_controls_inset(ui.ctx()) as i8;
    let side = ((WIDTH - BUTTON) / 2.0) as i8;
    egui::Panel::left("rail")
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin {
            left: side,
            right: side,
            top,
            bottom: 14,
        }))
        .show(ui, |ui| contents(app, ui));
}

fn contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let page = app.page().clone();
    ui.spacing_mut().item_spacing.y = 8.0;
    logo(ui);
    ui.add_space(8.0);
    let current = |current| Look {
        current,
        open: false,
    };
    let open = |open| Look {
        current: false,
        open,
    };
    let home = gettext(locale, "Home");
    if button(
        ui,
        &palette,
        Icon::House,
        &home,
        current(page == Page::Home),
    )
    .clicked()
    {
        app.actions.push(Action::Open(Page::Home));
    }
    let search = gettext(locale, "Search");
    if button(
        ui,
        &palette,
        Icon::Search,
        &search,
        current(page == Page::Search),
    )
    .clicked()
    {
        app.actions.push(Action::FocusSearch);
    }
    let shown = app.settings.sidebar_visible;
    let library = if shown {
        super::keys::platform_shortcut(
            &gettext(locale, "Hide sidebar (Ctrl+B)"),
            &gettext(locale, "Hide sidebar (Cmd+B)"),
        )
        .to_owned()
    } else {
        super::keys::platform_shortcut(
            &gettext(locale, "Show sidebar (Ctrl+B)"),
            &gettext(locale, "Show sidebar (Cmd+B)"),
        )
        .to_owned()
    };
    if button(ui, &palette, Icon::Library, &library, open(shown)).clicked() {
        app.actions.push(Action::ToggleSidebar);
    }
    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
        super::topbar::account(app, ui);
        let settings = gettext(locale, "Settings");
        if button(
            ui,
            &palette,
            Icon::Settings,
            &settings,
            current(page == Page::Settings),
        )
        .clicked()
        {
            app.actions.push(Action::Open(Page::Settings));
        }
        let friends = gettext(locale, "Listening activity");
        if button(
            ui,
            &palette,
            Icon::Users,
            &friends,
            open(app.show_friends_panel),
        )
        .clicked()
        {
            app.actions.push(Action::ToggleFriendsPanel);
        }
        if app.visualizers_available() {
            let tip = super::keys::platform_shortcut(
                &gettext(locale, "MilkDrop visualiser (Ctrl+Shift+K)"),
                &gettext(locale, "MilkDrop visualiser (Cmd+Shift+K)"),
            )
            .to_owned();
            if button(
                ui,
                &palette,
                Icon::AudioLines,
                &tip,
                open(app.settings.milkdrop_open),
            )
            .clicked()
            {
                app.actions.push(Action::ToggleWinampMilkdrop);
            }
        }
    });
}

/// The app's own icon, uploaded once.
fn logo(ui: &mut egui::Ui) {
    const PIXELS: usize = 128;
    let id = egui::Id::unique("rail-logo");
    let texture = ui
        .data(|data| data.get_temp::<egui::TextureHandle>(id))
        .unwrap_or_else(|| {
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [PIXELS; 2],
                &crate::util::app_icon_rgba(PIXELS),
            );
            let texture = ui
                .ctx()
                .load_texture("rail-logo", image, egui::TextureOptions::LINEAR);
            ui.data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        });
    let (rect, _) = ui.allocate_exact_size(vec2(BUTTON, LOGO), Sense::hover());
    egui::Image::new((texture.id(), Vec2::splat(LOGO)))
        .paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(LOGO)));
}

fn button(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    look: Look,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::click());
    let chosen = look.current || look.open;
    if ui.is_rect_visible(rect) {
        if look.open || response.hovered() {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(theme::RADIUS),
                palette
                    .text
                    .gamma_multiply(if look.open { 0.10 } else { 0.06 }),
            );
        }
        if look.current {
            let edge = rect.left() - (WIDTH - BUTTON) / 2.0;
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(edge, rect.center().y - 9.0),
                    pos2(edge + 3.0, rect.center().y + 9.0),
                ),
                CornerRadius::same(1),
                palette.text,
            );
        }
        let color = if chosen || response.hovered() || response.has_focus() {
            palette.text
        } else {
            palette.secondary
        };
        theme::paint_icon(ui, icon, rect, 20.0, color);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), chosen, label)
    });
    theme::focus_ring(ui, &response);
    response.on_hover_text(label)
}

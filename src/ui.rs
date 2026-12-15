use std::sync::Arc;
use bevy::ecs::relationship::RelationshipSourceCollection;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::{Button, MenuAction, MenuButton, MenuEvent, MenuItem, MenuLayout, MenuPopup};
use bevy::ui_widgets::popover::{Popover, PopoverAlign, PopoverPlacement, PopoverSide};
use crate::game::port::{get_available_ports, CurrentPort, PortSelected};

const GREEN: Color = Color::hsla(105.,1.,0.5,1.);

#[derive(Component, Default, Clone)]
struct MenuAnchor;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup);
}

fn ui_root() -> impl Scene {
    bsn! {
        Node{
            width: percent(100.),
            height: percent(100.),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::FlexStart,
        }
    }
}

fn menu_button() -> impl Scene {
    bsn! {
        Node {
            width: px(150.),
            height: px(50.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border:UiRect::all(px(1.)),
            border_radius: BorderRadius::px(5.,5.,5.,5.)
        }
        Button
        MenuAnchor
        MenuButton
        BackgroundColor(Color::hsla(0.,0.,0.2,1.))
        BorderColor::all(GREEN)
        Children [
            Text("Port Select")
            TextFont {
                font_size: px(20.)
            }
            TextColor(GREEN)
            --
            @port_select()
        ]

    }
}

fn on_menu_button_press(
    event:On<PointerPress>,
    button_query: Query<(Entity, &Children), With<MenuItem>>,
    text_query: Query<&Text>,
    mut current_port: ResMut<CurrentPort>,
    mut commands: Commands
) {
    let (_, children) = button_query.get(event.entity).unwrap();
    let text = children.iter().find_map(|c| {text_query.get(c).ok()}).unwrap();

    let t = text.0.clone();

    println!("port selected: {}", t);

    let current_port = Arc::clone(&current_port.0);
    *current_port.lock().unwrap() = false;
    
    commands.trigger(PortSelected {
        port: t
    });
}
//CHANGING BETWEEN PORTS WITHOUT PROBLEMS IS NOT POSSIBLE DUE TO BUGS SORRY
fn port_select() -> impl Scene {
    bsn! {
        Node {
            width: px(300.),
            height: px(300.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column
        }
        MenuPopup {
            layout: MenuLayout::Column
        }
        Popover {
            positions: vec![
                    PopoverPlacement {
                        side: PopoverSide::Bottom,
                        align: PopoverAlign::Start,
                        gap: 2.0,
                    },
                    PopoverPlacement {
                        side: PopoverSide::Top,
                        align: PopoverAlign::Start,
                        gap: 2.0,
                    },
                ],
                window_margin: 10.0,
        }
    }
}

fn menu_item(name: &str) -> impl Scene {
    bsn! {
        Node {
            width: px(150.),
            height: px(35.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border:UiRect::all(px(2.)),
            border_radius: BorderRadius::px(5.,5.,5.,5.)
        }
        Button
        MenuItem
        BackgroundColor(Color::hsla(0.,0.,0.2,1.))
        BorderColor::all(GREEN)
        on(on_menu_button_press)
        Children [
            Text(name)
            TextFont {
                font_size: px(10.)
            }
            TextColor(GREEN)
        ]
    }
}

fn add_menu_items(
    popup: Entity,
    mut commands: Commands
) {
    for info in get_available_ports() {
        let p = popup.entity();
        let item = commands.spawn_scene(menu_item(info.port_name.as_str())).id();

        commands.entity(p).add_child(item);
    }
}

fn on_menu_action(
    event: On<MenuEvent>,
    anchor_query: Single<(Entity, &Children), With<MenuAnchor>>,
    popup_query: Query<Entity, With<MenuPopup>>,
    mut focus: ResMut<InputFocus>,
    mut commands: Commands,
) {
    let (anchor, children) = anchor_query.into_inner();
    let popup = children.iter().find_map(|c| {popup_query.get(c).ok()});

    match event.action {
        MenuAction::Open(_) => {
            if popup.is_none() {
                let p = commands.spawn_scene(port_select()).id();
                commands.entity(anchor).add_child(p);
                add_menu_items(p, commands);
            }
        },
        MenuAction::CloseAll => {
            if let Some(p) = popup {
                commands.entity(p).despawn();
            }
        },
        MenuAction::Toggle => match popup {
            Some(p) => {
                commands.entity(p).despawn()
            },
            None => {
                let p = commands.spawn_scene(port_select()).id();
                commands.entity(anchor).add_child(p);
                add_menu_items(p, commands);
            }
        },
        MenuAction::FocusRoot => {
            focus.set(anchor, FocusCause::Navigated);
        },
    }
}

fn setup(
    mut commands: Commands
) {
    commands.spawn_scene(bsn! {
            @ui_root()
            Children [
                @menu_button()
                on(on_menu_action)
            ]
        }
    );
}
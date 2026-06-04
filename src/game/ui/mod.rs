use crate::prelude::*;
use crate::game::states::GameState;
use crate::game::setup::GameWorldSpawned;

pub struct CustomUIPlugin;

impl Plugin for CustomUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiPlugin)
            .add_systems(
                OnEnter(GameState::MainMenu),
                (exit_menu, ui::despawn_entities_with::<GameWorldSpawned>, setup_main_menu),
            )
            .add_systems(OnExit(GameState::MainMenu), exit_menu)
            .add_systems(
                OnEnter(GameState::Paused),
                setup_pause_menu,
            )
            .add_systems(OnExit(GameState::Paused), exit_menu)
            .add_systems(
                OnEnter(GameState::Settings),
                setup_settings_menu,
            )
            .add_systems(OnExit(GameState::Settings), exit_menu)
            .add_systems(
                Update,
                (
                    handle_pause_input.run_if(in_state(GameState::Playing)),
                    (update_settings_ui, handle_rebinding).run_if(in_state(GameState::Settings)),
                ),
            );
    }
}

#[derive(Component)]
pub struct ResolutionText;

#[derive(Component)]
pub struct FullscreenText;

#[derive(Component)]
pub struct ResizableText;

#[derive(Component)]
pub struct JumpKeyText;

#[derive(Component)]
pub struct CrouchKeyText;

pub fn handle_pause_input(
    action: Query<&ActionState<GlobalAction>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for action_state in &action {
        if action_state.just_pressed(&GlobalAction::Pause) {
            next_state.set(GameState::Paused);
            return;
        }
    }
}

pub fn setup_main_menu(
    mut commands: Commands,
    camera: Query<Entity, With<Camera2d>>,
) {
    if camera.iter().next().is_none() {
        commands.spawn((
            Name::new("UI Camera"),
            Camera2d,
            Camera {
                clear_color: ClearColorConfig::None,
                order: 1,
                ..default()
            },
        ));
    }

    ui_screen_root!(commands, "Main Menu", Color::srgb(0.1, 0.1, 0.15))
        .with_children(|parent| {
            ui_text!(parent, "BEVY PLAYGROUND", 48.0, Color::WHITE);
            
            ui_button!(
                parent,
                "Start Game",
                ButtonColors::blue(),
                MenuButton { action: () },
                |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::Playing);
                }
            );

            ui_button!(
                parent,
                "Settings",
                ButtonColors::blue(),
                MenuButton { action: () },
                |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::Settings);
                }
            );
        });
}

pub fn setup_pause_menu(
    mut commands: Commands,
) {
    ui_screen_root!(commands, "Pause Menu", Color::oklcha(0.0, 0.0, 0.0, 0.7))
        .with_children(|parent| {
            ui_text!(parent, "PAUSED", 48.0, Color::WHITE);
            
            ui_button!(
                parent,
                "Resume",
                ButtonColors::green(),
                MenuButton { action: () },
                |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::Playing);
                }
            );

            ui_button!(
                parent,
                "Quit to Menu",
                ButtonColors::red(),
                MenuButton { action: () },
                |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::MainMenu);
                }
            );
        });
}

pub fn setup_settings_menu(
    mut commands: Commands,
) {
    let blue = ButtonColors::blue();

    ui_screen_root!(commands, "Settings Menu", Color::srgb(0.1, 0.1, 0.15))
        .with_children(|parent| {
            ui_text!(parent, "SETTINGS", 48.0, Color::WHITE);

            // Resolution Button
            parent.spawn((
                Name::new("Resolution Button"),
                ButtonBundle::new(blue.normal, blue.hovered, blue.pressed),
            ))
            .observe(|_trigger: On<Pointer<Click>>, mut window_query: Query<&mut Window>| {
                if let Some(mut window) = window_query.iter_mut().next() {
                    if window.resolution.width() == 1280.0 {
                        window.resolution.set(1920.0, 1080.0);
                    } else {
                        window.resolution.set(1280.0, 720.0);
                    }
                }
            })
            .with_children(|p| {
                p.spawn((
                    univis_ui::widget::text_label::UTextLabel {
                        text: "Resolution: ...".into(),
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                    ResolutionText,
                ));
            });

            // Fullscreen Button
            parent.spawn((
                Name::new("Fullscreen Button"),
                ButtonBundle::new(blue.normal, blue.hovered, blue.pressed),
            ))
            .observe(|_trigger: On<Pointer<Click>>, mut window_query: Query<&mut Window>| {
                if let Some(mut window) = window_query.iter_mut().next() {
                    window.mode = match window.mode {
                        bevy::window::WindowMode::Windowed => bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary),
                        _ => bevy::window::WindowMode::Windowed,
                    };
                }
            })
            .with_children(|p| {
                p.spawn((
                    univis_ui::widget::text_label::UTextLabel {
                        text: "Fullscreen: ...".into(),
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                    FullscreenText,
                ));
            });

            // Resizable Button
            parent.spawn((
                Name::new("Resizable Button"),
                ButtonBundle::new(blue.normal, blue.hovered, blue.pressed),
            ))
            .observe(|_trigger: On<Pointer<Click>>, mut window_query: Query<&mut Window>| {
                if let Some(mut window) = window_query.iter_mut().next() {
                    window.resizable = !window.resizable;
                }
            })
            .with_children(|p| {
                p.spawn((
                    univis_ui::widget::text_label::UTextLabel {
                        text: "Resizable: ...".into(),
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                    ResizableText,
                ));
            });

            // Jump Rebind Button
            parent.spawn((
                Name::new("Jump Rebind Button"),
                ButtonBundle::new(blue.normal, blue.hovered, blue.pressed),
            ))
            .observe(|_trigger: On<Pointer<Click>>, mut rebinding: ResMut<RebindingState>| {
                rebinding.action = Some(BasePlayerAction::Jump);
            })
            .with_children(|p| {
                p.spawn((
                    univis_ui::widget::text_label::UTextLabel {
                        text: "Jump: ...".into(),
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                    JumpKeyText,
                ));
            });

            // Crouch Rebind Button
            parent.spawn((
                Name::new("Crouch Rebind Button"),
                ButtonBundle::new(blue.normal, blue.hovered, blue.pressed),
            ))
            .observe(|_trigger: On<Pointer<Click>>, mut rebinding: ResMut<RebindingState>| {
                rebinding.action = Some(BasePlayerAction::Crouch);
            })
            .with_children(|p| {
                p.spawn((
                    univis_ui::widget::text_label::UTextLabel {
                        text: "Crouch: ...".into(),
                        font_size: 20.0,
                        color: Color::WHITE,
                        ..default()
                    },
                    CrouchKeyText,
                ));
            });

            // Back Button
            ui_button!(
                parent,
                "Back to Menu",
                ButtonColors::red(),
                MenuButton { action: () },
                |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::MainMenu);
                }
            );
        });
}

pub fn update_settings_ui(
    window_query: Query<&Window>,
    input_map: Res<PlayerInputMap>,
    rebinding: Res<RebindingState>,
    mut res_query: Query<&mut univis_ui::widget::text_label::UTextLabel, (With<ResolutionText>, Without<FullscreenText>, Without<ResizableText>, Without<JumpKeyText>, Without<CrouchKeyText>)>,
    mut fs_query: Query<&mut univis_ui::widget::text_label::UTextLabel, (With<FullscreenText>, Without<ResolutionText>, Without<ResizableText>, Without<JumpKeyText>, Without<CrouchKeyText>)>,
    mut rz_query: Query<&mut univis_ui::widget::text_label::UTextLabel, (With<ResizableText>, Without<ResolutionText>, Without<FullscreenText>, Without<JumpKeyText>, Without<CrouchKeyText>)>,
    mut jump_query: Query<&mut univis_ui::widget::text_label::UTextLabel, (With<JumpKeyText>, Without<ResolutionText>, Without<FullscreenText>, Without<ResizableText>, Without<CrouchKeyText>)>,
    mut crouch_query: Query<&mut univis_ui::widget::text_label::UTextLabel, (With<CrouchKeyText>, Without<ResolutionText>, Without<FullscreenText>, Without<ResizableText>, Without<JumpKeyText>)>,
) {
    let Some(window) = window_query.iter().next() else { return; };

    if let Some(mut res) = res_query.iter_mut().next() {
        res.text = format!("Resolution: {}x{}", window.resolution.width() as i32, window.resolution.height() as i32).into();
    }

    if let Some(mut fs) = fs_query.iter_mut().next() {
        fs.text = format!("Fullscreen: {}", match window.mode {
            bevy::window::WindowMode::Windowed => "OFF",
            _ => "ON",
        }).into();
    }

    if let Some(mut rz) = rz_query.iter_mut().next() {
        rz.text = format!("Resizable: {}", if window.resizable { "ON" } else { "OFF" }).into();
    }

    if let Some(mut jump) = jump_query.iter_mut().next() {
        if rebinding.action == Some(BasePlayerAction::Jump) {
            jump.text = "Jump: Press Key...".into();
        } else {
            let binds = input_map.0.get(&BasePlayerAction::Jump);
            if let Some(binds_vec) = binds {
                if binds_vec.is_empty() {
                    jump.text = "Jump: [None]".into();
                } else {
                    jump.text = format!("Jump: {:?}", binds_vec[0]).into();
                }
            } else {
                jump.text = "Jump: [None]".into();
            }
        }
    }

    if let Some(mut crouch) = crouch_query.iter_mut().next() {
        if rebinding.action == Some(BasePlayerAction::Crouch) {
            crouch.text = "Crouch: Press Key...".into();
        } else {
            let binds = input_map.0.get(&BasePlayerAction::Crouch);
            if let Some(binds_vec) = binds {
                if binds_vec.is_empty() {
                    crouch.text = "Crouch: [None]".into();
                } else {
                    crouch.text = format!("Crouch: {:?}", binds_vec[0]).into();
                }
            } else {
                crouch.text = "Crouch: [None]".into();
            }
        }
    }
}

pub fn handle_rebinding(
    mut rebinding: ResMut<RebindingState>,
    mut input_map: ResMut<PlayerInputMap>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if let Some(action) = rebinding.action {
        if let Some(key) = keys.get_just_pressed().next() {
            input_map.0.clear_action(&action);
            input_map.0.insert(action, *key);
            rebinding.action = None;
        }
    }
}

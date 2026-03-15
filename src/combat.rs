use bevy::prelude::*;

use crate::app_state::GameState;
use crate::player::{LocalPlayer, LookState, Player, RemotePlayer, RespawnTimer};
use crate::projectile::spawn_rocket;
use crate::weapon::{Cooldown, damage, fire_interval, is_projectile, recoil, weapon_name};

pub struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ensure_cooldown)
            .add_systems(Update, (fire, cleanup_dead).run_if(in_state(GameState::InGame)));
    }
}

fn ensure_cooldown(mut commands: Commands, q: Query<Entity, (With<Player>, Without<Cooldown>)>) {
    for e in &q {
        commands.entity(e).insert(Cooldown::default());
    }
}

fn fire(
    buttons: Res<ButtonInput<MouseButton>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut look: ResMut<LookState>,
    mut local: Query<(&Transform, &Player, &mut Cooldown), With<LocalPlayer>>,
    mut remote: Query<(&Transform, &mut Player), With<RemotePlayer>>,
) {
    let Ok((t, p, mut cd)) = local.single_mut() else { return; };
    if !buttons.pressed(MouseButton::Left) || cd.0 > 0.0 {
        return;
    }
    cd.0 = fire_interval(p.weapon);
    look.kick += recoil(p.weapon);
    println!("synth shot: {}", weapon_name(p.weapon));
    let d = damage(p.weapon);
    let dir = t.forward().as_vec3();
    if is_projectile(p.weapon) {
        spawn_rocket(&mut commands, &mut meshes, &mut materials, t.translation + dir * 0.8, dir, d);
    } else {
        for (rt, mut rp) in &mut remote {
            let to = rt.translation - t.translation;
            if to.length_squared() < 6400.0 && dir.dot(to.normalize_or_zero()) > 0.995 {
                rp.hp -= d;
            }
        }
    }
}

fn cleanup_dead(mut commands: Commands, q: Query<(Entity, &Player), (With<LocalPlayer>, Without<RespawnTimer>)>) {
    for (e, p) in &q {
        if p.hp <= 0 {
            commands.entity(e).insert(RespawnTimer(3.0));
        }
    }
}

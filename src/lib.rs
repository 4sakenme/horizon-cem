pub mod expr;
pub mod loader;
pub mod parser;
pub mod runtime;

use loader::{scan_resourcepacks_dir, CemPack, LoadError};
use mod_api::{
    EntityRenderState, FrameModelPoseEdit, Hooks, LivingModelPosedEvent, LoopContext, PartPose,
    Pose,
};
use runtime::{EntityState, ModelRuntime, PartTransform};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Core CEM mod state holding loaded resourcepacks and compiled entity runtimes.
#[derive(Default)]
pub struct HorizonCemState {
    pub initialized: bool,
    pub packs: Vec<CemPack>,
    pub runtimes: HashMap<String, ModelRuntime>,
}

impl HorizonCemState {
    pub fn load_from_resourcepacks(&mut self, dir: &Path) -> Vec<(PathBuf, LoadError)> {
        let mut errors = Vec::new();
        for res in scan_resourcepacks_dir(dir) {
            match res {
                Ok(pack) => {
                    for (model_name, jem) in &pack.models {
                        match ModelRuntime::from_jem(jem) {
                            Ok(rt) => {
                                self.runtimes.insert(model_name.clone(), rt);
                            }
                            Err(err) => {
                                eprintln!(
                                    "[horizon-cem] failed to compile '{model_name}.jem' in '{}': {err}",
                                    pack.pack_name
                                );
                            }
                        }
                    }
                    self.packs.push(pack);
                }
                Err((path, err)) => errors.push((path, err)),
            }
        }
        errors
    }

    pub fn ensure_loaded(&mut self) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        let dir = default_resourcepacks_dir();
        if dir.is_dir() {
            for (path, err) in self.load_from_resourcepacks(&dir) {
                eprintln!("[horizon-cem] failed to load '{}': {err}", path.display());
            }
        }
    }

    pub fn evaluate_model(
        &mut self,
        model_name: &str,
        state: &EntityState,
        model: &mut FrameModelPoseEdit,
    ) {
        let Some(rt) = self.runtimes.get_mut(model_name) else {
            return;
        };
        rt.evaluate_with_base(state, |part_name| {
            model.pose_by_name(part_name).map(|p| PartTransform {
                position: glam::Vec3::new(p.x, p.y, p.z),
                rotation: glam::Vec3::new(p.x_rot, p.y_rot, p.z_rot),
                scale: glam::Vec3::new(p.x_scale, p.y_scale, p.z_scale),
                visible: true,
            })
        });

        // Both OptiFine/EMF animations and `PartPose` use texels for translation and radians for rotation.
        for name in rt.part_names() {
            let Some(tf) = rt.part_transform(name) else {
                continue;
            };
            let mut pose = PartPose::offset_and_rotation(
                tf.position.x,
                tf.position.y,
                tf.position.z,
                tf.rotation.x,
                tf.rotation.y,
                tf.rotation.z,
            );
            if tf.visible {
                pose.x_scale = tf.scale.x;
                pose.y_scale = tf.scale.y;
                pose.z_scale = tf.scale.z;
            } else {
                pose.x_scale = 0.0;
                pose.y_scale = 0.0;
                pose.z_scale = 0.0;
            }
            let _ = model.set_pose_by_name(name, pose);
        }
    }
}

#[derive(Default)]
pub struct HorizonCemMod {
    state: Mutex<HorizonCemState>,
}

#[mod_api::horizon_mod]
impl Hooks for HorizonCemMod {
    fn living_model_posed(&self, _context: &dyn LoopContext, event: &mut LivingModelPosedEvent<'_>) {
        // Only pose the primary body layer (`...#main`), leaving armor/cape layers untouched.
        let Some(model_name) = layer_to_model_name(event.layer) else {
            return;
        };
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        state.ensure_loaded();
        if !state.runtimes.contains_key(model_name) {
            return;
        }
        let entity_state = map_entity_state(event.entity);
        state.evaluate_model(model_name, &entity_state, event.model);
    }
}

fn layer_to_model_name(layer: &str) -> Option<&str> {
    let (id, variant) = layer.split_once('#')?;
    if variant != "main" {
        return None;
    }
    Some(id.strip_prefix("minecraft:").unwrap_or(id))
}

fn map_entity_state(entity: &EntityRenderState) -> EntityState {
    let mut out = EntityState {
        time: entity.age,
        age: entity.age,
        is_on_ground: true,
        render_shadow: true,
        ..Default::default()
    };
    if let Some(living) = entity.living {
        out.limb_swing = living.walk_animation_pos;
        out.limb_speed = living.walk_animation_speed;
        out.head_yaw = living.y_rot;
        out.head_pitch = living.x_rot;
        out.is_hurt = living.has_red_overlay;
        out.is_in_water = living.is_in_water;
        out.death_time = living.death_time;
        out.is_sneaking = living.pose == Pose::Crouching;
        out.is_swimming = living.pose == Pose::Swimming;
        out.is_gliding = living.pose == Pose::FallFlying;
    }
    // shortcut: `EntityRenderState`/`LivingRenderState` do not expose `swing_progress`, `is_sprinting`, `is_riding`, or `health` yet; keep defaults until exposed.
    out
}

fn default_resourcepacks_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("HORIZON_RESOURCEPACKS_DIR") {
        return PathBuf::from(dir);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/horizon/resourcepacks")
}

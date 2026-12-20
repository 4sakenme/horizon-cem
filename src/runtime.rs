use crate::expr::{
    compile, CompileError, CompiledExpr, EntityVar, EvalContext, PartProp, SymbolTable,
};
use crate::parser::{JemModel, JemPart};
use glam::Vec3;

#[derive(Debug, Clone, Default)]
pub struct EntityState {
    pub time: f32,
    pub age: f32,
    pub limb_swing: f32,
    pub limb_speed: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub swing_progress: f32,
    pub is_sprinting: bool,
    pub is_sneaking: bool,
    pub is_swimming: bool,
    pub is_riding: bool,
    pub is_hurt: bool,
    pub health: f32,
    pub is_jumping: bool,
    pub is_gliding: bool,
    pub is_in_water: bool,
    pub is_on_ground: bool,
    pub is_first_person_hand: bool,
    pub is_right_handed: bool,
    pub is_using_item: bool,
    pub is_swinging_right_arm: bool,
    pub is_swinging_left_arm: bool,
    pub is_blocking: bool,
    pub is_paused: bool,
    pub frame_counter: f32,
    pub hurt_time: f32,
    pub death_time: f32,
    pub max_health: f32,
    pub render_shadow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartTransform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
    pub visible: bool,
}

impl Default for PartTransform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            visible: true,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum AssignTarget {
    Var(u16),
    VarBool(u16),
    Part(u16, PartProp),
}

#[derive(Debug, Clone)]
struct CompiledAssign {
    target: AssignTarget,
    expr: CompiledExpr,
}

#[derive(Debug, Clone)]
pub struct ModelRuntime {
    syms: SymbolTable,
    base_poses: Vec<PartTransform>,
    assigns: Vec<CompiledAssign>,
    vars: Vec<f32>,
    varbs: Vec<f32>,
    parts: Vec<PartTransform>,
    stack: Vec<f32>,
}

struct EvalView<'a> {
    state: &'a EntityState,
    vars: &'a [f32],
    varbs: &'a [f32],
    parts: &'a [PartTransform],
}

impl<'a> EvalContext for EvalView<'a> {
    #[inline]
    fn entity_var(&self, var: EntityVar) -> f32 {
        match var {
            EntityVar::Time => self.state.time,
            EntityVar::Age => self.state.age,
            EntityVar::LimbSwing => self.state.limb_swing,
            EntityVar::LimbSpeed => self.state.limb_speed,
            EntityVar::HeadYaw => self.state.head_yaw,
            EntityVar::HeadPitch => self.state.head_pitch,
            EntityVar::SwingProgress => self.state.swing_progress,
            EntityVar::IsSprinting => b2f(self.state.is_sprinting),
            EntityVar::IsSneaking => b2f(self.state.is_sneaking),
            EntityVar::IsSwimming => b2f(self.state.is_swimming),
            EntityVar::IsRiding => b2f(self.state.is_riding),
            EntityVar::IsHurt => b2f(self.state.is_hurt),
            EntityVar::Health => self.state.health,
            EntityVar::IsJumping => b2f(self.state.is_jumping),
            EntityVar::IsGliding => b2f(self.state.is_gliding),
            EntityVar::IsInWater => b2f(self.state.is_in_water),
            EntityVar::IsOnGround => b2f(self.state.is_on_ground),
            EntityVar::IsFirstPersonHand => b2f(self.state.is_first_person_hand),
            EntityVar::IsRightHanded => b2f(self.state.is_right_handed),
            EntityVar::IsUsingItem => b2f(self.state.is_using_item),
            EntityVar::IsSwingingRightArm => b2f(self.state.is_swinging_right_arm),
            EntityVar::IsSwingingLeftArm => b2f(self.state.is_swinging_left_arm),
            EntityVar::IsBlocking => b2f(self.state.is_blocking),
            EntityVar::IsPaused => b2f(self.state.is_paused),
            EntityVar::FrameCounter => self.state.frame_counter,
            EntityVar::HurtTime => self.state.hurt_time,
            EntityVar::DeathTime => self.state.death_time,
            EntityVar::MaxHealth => self.state.max_health,
            EntityVar::RenderShadow => b2f(self.state.render_shadow),
            EntityVar::Unknown => 0.0,
        }
    }

    #[inline]
    fn var(&self, id: u16) -> f32 {
        self.vars.get(id as usize).copied().unwrap_or(0.0)
    }

    #[inline]
    fn varb(&self, id: u16) -> f32 {
        self.varbs.get(id as usize).copied().unwrap_or(0.0)
    }

    #[inline]
    fn part_prop(&self, part_id: u16, prop: PartProp) -> f32 {
        let Some(p) = self.parts.get(part_id as usize) else {
            return 0.0;
        };
        match prop {
            PartProp::Rx => p.rotation.x,
            PartProp::Ry => p.rotation.y,
            PartProp::Rz => p.rotation.z,
            PartProp::Tx => p.position.x,
            PartProp::Ty => p.position.y,
            PartProp::Tz => p.position.z,
            PartProp::Sx => p.scale.x,
            PartProp::Sy => p.scale.y,
            PartProp::Sz => p.scale.z,
            PartProp::Visible => b2f(p.visible),
        }
    }
}

#[inline]
fn b2f(v: bool) -> f32 {
    if v { 1.0 } else { 0.0 }
}

fn collect_parts_and_anims(
    part: &JemPart,
    syms: &mut SymbolTable,
    base_poses: &mut Vec<PartTransform>,
    raw_anims: &mut Vec<(String, String)>,
) {
    if let Some(name) = part.id.as_deref().or(part.part.as_deref()) {
        let pid = syms.intern_part(name) as usize;
        if pid >= base_poses.len() {
            base_poses.resize(pid + 1, PartTransform::default());
        }
        let mut pose = PartTransform::default();
        if let Some(t) = part.translate {
            pose.position = Vec3::from_array(t);
        }
        if let Some(r) = part.rotate {
            pose.rotation = Vec3::new(r[0].to_radians(), r[1].to_radians(), r[2].to_radians());
        }
        if let Some(s) = part.scale {
            pose.scale = Vec3::splat(s);
        }
        base_poses[pid] = pose;
    }

    for group in &part.animations {
        for (k, v) in &group.0 {
            raw_anims.push((k.clone(), v.clone()));
        }
    }
    for sub in &part.submodels {
        collect_parts_and_anims(sub, syms, base_poses, raw_anims);
    }
}

impl ModelRuntime {
    pub fn from_jem(model: &JemModel) -> Result<Self, CompileError> {
        let mut syms = SymbolTable::new();
        let mut base_poses = Vec::new();
        let mut raw_anims = Vec::new();

        for part in &model.models {
            collect_parts_and_anims(part, &mut syms, &mut base_poses, &mut raw_anims);
        }

        let mut assigns = Vec::with_capacity(raw_anims.len());
        for (key, expr_str) in raw_anims {
            let target = if key.starts_with("var.") {
                AssignTarget::Var(syms.intern_var(&key))
            } else if key.starts_with("varb.") {
                AssignTarget::VarBool(syms.intern_varb(&key))
            } else if let Some((part_name, prop_str)) = key.rsplit_once('.') {
                let prop = PartProp::from_name(prop_str).ok_or_else(|| CompileError {
                    message: format!("unknown part property '{prop_str}' in '{key}'"),
                    pos: 0,
                })?;
                let pid = syms.intern_part(part_name);
                AssignTarget::Part(pid, prop)
            } else {
                return Err(CompileError {
                    message: format!("invalid animation target '{key}'"),
                    pos: 0,
                });
            };
            let expr = compile(&expr_str, &mut syms)?;
            assigns.push(CompiledAssign { target, expr });
        }

        if base_poses.len() < syms.part_count() {
            base_poses.resize(syms.part_count(), PartTransform::default());
        }

        let vars = vec![0.0; syms.var_count()];
        let varbs = vec![0.0; syms.varb_count()];
        let parts = base_poses.clone();

        Ok(Self {
            syms,
            base_poses,
            assigns,
            vars,
            varbs,
            parts,
            stack: Vec::with_capacity(32),
        })
    }

    pub fn evaluate(&mut self, state: &EntityState) {
        self.evaluate_with_base(state, |_| None);
    }

    /// Evaluates all CEM expressions after seeding each part from `base_reader` (e.g. vanilla `FrameModelPoseEdit`).
    pub fn evaluate_with_base(
        &mut self,
        state: &EntityState,
        mut base_reader: impl FnMut(&str) -> Option<PartTransform>,
    ) {
        self.parts.copy_from_slice(&self.base_poses);
        for (idx, name) in self.syms.part_names().iter().enumerate() {
            if let Some(base) = base_reader(name) {
                self.parts[idx] = base;
            }
        }

        for assign in &self.assigns {
            let val = {
                let view = EvalView {
                    state,
                    vars: &self.vars,
                    varbs: &self.varbs,
                    parts: &self.parts,
                };
                let v = assign.expr.eval(&view, &mut self.stack);
                if v.is_finite() { v } else { 0.0 }
            };

            match assign.target {
                AssignTarget::Var(id) => self.vars[id as usize] = val,
                AssignTarget::VarBool(id) => {
                    self.varbs[id as usize] = if val != 0.0 { 1.0 } else { 0.0 };
                }
                AssignTarget::Part(pid, prop) => {
                    let p = &mut self.parts[pid as usize];
                    match prop {
                        PartProp::Rx => p.rotation.x = val,
                        PartProp::Ry => p.rotation.y = val,
                        PartProp::Rz => p.rotation.z = val,
                        PartProp::Tx => p.position.x = val,
                        PartProp::Ty => p.position.y = val,
                        PartProp::Tz => p.position.z = val,
                        PartProp::Sx => p.scale.x = val,
                        PartProp::Sy => p.scale.y = val,
                        PartProp::Sz => p.scale.z = val,
                        PartProp::Visible => p.visible = val != 0.0,
                    }
                }
            }
        }
    }

    pub fn part_transform(&self, name: &str) -> Option<&PartTransform> {
        self.syms
            .part_id(name)
            .and_then(|id| self.parts.get(id as usize))
    }

    pub fn part_names(&self) -> &[String] {
        self.syms.part_names()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::load_pack_from_zip;
    use std::path::Path;

    #[test]
    fn compile_and_evaluate_fa_player_all_animations() {
        let path = Path::new("/home/kuro/.local/share/horizon/resourcepacks/FA+Player-v1.1.zip");
        if !path.exists() {
            return;
        }
        let pack = load_pack_from_zip(path).expect("load FA+Player-v1.1.zip");
        let player = pack.models.get("player").expect("player.jem");
        let mut rt = ModelRuntime::from_jem(player).expect("compile all FA+Player expressions");

        let states = [
            EntityState {
                time: 1.0,
                age: 20.0,
                is_on_ground: true,
                health: 20.0,
                max_health: 20.0,
                ..Default::default()
            },
            EntityState {
                time: 2.5,
                age: 50.0,
                limb_swing: 8.0,
                limb_speed: 0.9,
                is_sprinting: true,
                is_on_ground: true,
                health: 20.0,
                max_health: 20.0,
                ..Default::default()
            },
            EntityState {
                time: 3.0,
                age: 60.0,
                is_sneaking: true,
                swing_progress: 0.4,
                is_on_ground: true,
                health: 12.0,
                max_health: 20.0,
                ..Default::default()
            },
        ];

        for state in &states {
            rt.evaluate(state);
            for name in rt.part_names() {
                let tf = rt.part_transform(name).unwrap();
                assert!(tf.position.is_finite(), "non-finite position on {name}");
                assert!(tf.rotation.is_finite(), "non-finite rotation on {name}");
                assert!(tf.scale.is_finite(), "non-finite scale on {name}");
            }
        }
    }
}

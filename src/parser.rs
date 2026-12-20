use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JemModel {
    pub credit: Option<String>,
    pub texture: Option<String>,
    #[serde(rename = "textureSize")]
    pub texture_size: Option<[f32; 2]>,
    #[serde(rename = "shadowSize")]
    pub shadow_size: Option<f32>,
    #[serde(default)]
    pub models: Vec<JemPart>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JpmModel {
    pub credit: Option<String>,
    pub texture: Option<String>,
    #[serde(rename = "textureSize")]
    pub texture_size: Option<[f32; 2]>,
    pub id: Option<String>,
    #[serde(rename = "invertAxis")]
    pub invert_axis: Option<String>,
    pub translate: Option<[f32; 3]>,
    pub rotate: Option<[f32; 3]>,
    #[serde(default)]
    pub boxes: Vec<JemBox>,
    #[serde(default)]
    pub submodels: Vec<JemPart>,
    #[serde(default)]
    pub animations: Vec<AnimationGroup>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JemPart {
    pub part: Option<String>,
    pub id: Option<String>,
    /// External `.jpm` filename referenced by this part.
    pub model: Option<String>,
    #[serde(rename = "invertAxis")]
    pub invert_axis: Option<String>,
    pub translate: Option<[f32; 3]>,
    pub rotate: Option<[f32; 3]>,
    #[serde(default)]
    pub boxes: Vec<JemBox>,
    #[serde(default)]
    pub submodels: Vec<JemPart>,
    #[serde(default)]
    pub animations: Vec<AnimationGroup>,
    pub attach: Option<bool>,
    pub scale: Option<f32>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JemBox {
    pub coordinates: [f32; 6],
    #[serde(rename = "textureOffset")]
    pub texture_offset: Option<[f32; 2]>,
    #[serde(rename = "sizeAdd")]
    pub size_add: Option<f32>,
}

/// Ordered list of `(target, expression)` pairs in one `animations` object.
#[derive(Debug, Clone, Default)]
pub struct AnimationGroup(pub Vec<(String, String)>);

#[derive(Deserialize)]
#[serde(untagged)]
enum AnimValue {
    Str(String),
    Int(i64),
    Uint(u64),
    Float(f64),
    Bool(bool),
}

impl AnimValue {
    fn into_expr_string(self) -> String {
        match self {
            Self::Str(s) => s,
            Self::Int(n) => n.to_string(),
            Self::Uint(n) => n.to_string(),
            Self::Float(f) => f.to_string(),
            Self::Bool(b) => b.to_string(),
        }
    }
}

impl<'de> Deserialize<'de> for AnimationGroup {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct GroupVisitor;

        impl<'de> Visitor<'de> for GroupVisitor {
            type Value = AnimationGroup;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an animation object mapping target keys to expressions")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut entries = Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some((key, val)) = map.next_entry::<String, AnimValue>()? {
                    entries.push((key, val.into_expr_string()));
                }
                Ok(AnimationGroup(entries))
            }
        }

        deserializer.deserialize_map(GroupVisitor)
    }
}

pub fn parse_jem(input: &str) -> Result<JemModel, serde_json::Error> {
    serde_json::from_str(input)
}

pub fn parse_jpm(input: &str) -> Result<JpmModel, serde_json::Error> {
    serde_json::from_str(input)
}

impl JemPart {
    fn resolve_jpms<'a, F>(&mut self, resolver: &mut F)
    where
        F: FnMut(&str) -> Option<&'a JpmModel>,
    {
        if let Some(ref model_name) = self.model {
            if let Some(jpm) = resolver(model_name) {
                if self.id.is_none() {
                    self.id = jpm.id.clone();
                }
                if self.invert_axis.is_none() {
                    self.invert_axis = jpm.invert_axis.clone();
                }
                if self.translate.is_none() {
                    self.translate = jpm.translate;
                }
                if self.rotate.is_none() {
                    self.rotate = jpm.rotate;
                }
                self.boxes.extend(jpm.boxes.iter().cloned());
                self.submodels.extend(jpm.submodels.iter().cloned());
                self.animations.extend(jpm.animations.iter().cloned());
            }
        }
        for sub in &mut self.submodels {
            sub.resolve_jpms(resolver);
        }
    }

    fn collect_tree_lines(&self, depth: usize, out: &mut Vec<String>) {
        let indent = "  ".repeat(depth);
        let part = self.part.as_deref().unwrap_or("-");
        let id = self.id.as_deref().unwrap_or("-");
        let axis = self.invert_axis.as_deref().unwrap_or("-");
        let jpm = self
            .model
            .as_deref()
            .map(|m| format!(" model={m}"))
            .unwrap_or_default();
        out.push(format!(
            "{indent}part={part} id={id} axis={axis} boxes={}{jpm}",
            self.boxes.len()
        ));
        for sub in &self.submodels {
            sub.collect_tree_lines(depth + 1, out);
        }
    }

    fn collect_animation_keys(&self, out: &mut Vec<String>) {
        for group in &self.animations {
            for (k, _) in &group.0 {
                out.push(k.clone());
            }
        }
        for sub in &self.submodels {
            sub.collect_animation_keys(out);
        }
    }
}

impl JemModel {
    /// Recursively merges referenced `.jpm` `boxes`, `submodels`, and `animations` into parts.
    pub fn resolve_jpms<'a, F>(&mut self, mut resolver: F)
    where
        F: FnMut(&str) -> Option<&'a JpmModel>,
    {
        for part in &mut self.models {
            part.resolve_jpms(&mut resolver);
        }
    }

    pub fn bone_tree_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for part in &self.models {
            part.collect_tree_lines(0, &mut out);
        }
        out
    }

    pub fn animation_keys(&self) -> Vec<String> {
        let mut out = Vec::new();
        for part in &self.models {
            part.collect_animation_keys(&mut out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_PLAYER_JEM: &str = r#"{
        "textureSize": [64, 64],
        "models": [
            {
                "part": "root",
                "id": "root",
                "invertAxis": "xy",
                "translate": [0, 0, 0],
                "model": "a_player_variables.jpm"
            },
            {
                "part": "head",
                "id": "head",
                "invertAxis": "xy",
                "translate": [0, -24, 0],
                "boxes": [{"coordinates": [-4, 24, -4, 8, 8, 8], "textureOffset": [0, 0]}],
                "submodels": [{"id": "hat_extra", "invertAxis": "xy", "translate": [0, 0, 0]}],
                "animations": [
                    {
                        "var.test_num": 1.5,
                        "varb.flag": true,
                        "head.rx": "sin(time) * 0.2"
                    }
                ]
            }
        ]
    }"#;

    #[test]
    fn parse_sample_jem_preserves_tree_and_animation_order() {
        let mut jem = parse_jem(SAMPLE_PLAYER_JEM).expect("valid player.jem");
        let jpm = parse_jpm(r#"{"id":"vars","animations":[{"var.a":"1+2"}]}"#).expect("valid jpm");

        jem.resolve_jpms(|name| (name == "a_player_variables.jpm").then_some(&jpm));

        let tree = jem.bone_tree_lines();
        assert_eq!(tree.len(), 3);
        assert!(tree[0].contains("part=root"));
        assert!(tree[2].contains("id=hat_extra"));

        let keys = jem.animation_keys();
        assert_eq!(keys, vec!["var.a", "var.test_num", "varb.flag", "head.rx"]);
    }
}

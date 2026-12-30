use crate::{
    clip::{Clips, Pose},
    shade::Cubes,
    voxel::{self, Cut, Library, Model},
};
use bevy::{ecs::system::SystemParam, light::NotShadowCaster, prelude::*};
use std::{collections::HashMap, sync::Arc};
#[derive(Resource)]
pub struct Kit {
    pub library: Library,
    pub clips: HashMap<String, Clips>,
    meshes: HashMap<(String, bool, i8), Arc<Vec<Handle<Mesh>>>>,
    pub cubes: Handle<Cubes>,
    pub shell: Handle<Cubes>,
    pub smooth: bool,
}
impl Kit {
    pub fn load(cubes: Handle<Cubes>) -> Result<Self, String> {
        let root = voxel::assets();
        let mut library = Library::load(&root)?;
        let mut clips = HashMap::new();
        for (name, m) in &library.models {
            let file = format!("{name}.txt");
            if root.join("voxel/anim").join(&file).is_file() {
                let parts: Vec<_> = m.parts.iter().map(|p| p.name.as_str()).collect();
                clips.insert(name.clone(), Clips::load(&root, &file, &parts)?);
            }
        }
        let cube = Model::parse(
            "model block\npart main\njoint 0 0 0\npivot 1 0 1\nsize 2 2 2\nlayer 0-1\nww\nww\n",
            &library.palette,
        )?;
        library.models.insert("block".into(), Arc::new(cube));
        Ok(Self {
            library,
            clips,
            meshes: default(),
            cubes,
            shell: default(),
            smooth: true,
        })
    }
    fn parts(
        &mut self,
        name: &str,
        effect: i8,
        meshes: &mut Assets<Mesh>,
    ) -> Arc<Vec<Handle<Mesh>>> {
        let smooth = self.smooth && !matches!(name, "tide" | "star" | "post" | "block");
        let effect = match (name, effect) {
            ("joker_plain", 0) => -6,
            ("joker_color", 0) => -8,
            _ => effect,
        };
        let key = (name.to_owned(), smooth, effect);
        if let Some(m) = self.meshes.get(&key) {
            return m.clone();
        }
        let build = if smooth {
            voxel::smooth_meshes
        } else {
            voxel::meshes
        };
        let mut v = build(self.library.model(name), &self.library.palette, Cut::ALL);
        if matches!(effect, -6 | -8) {
            // Both jokers have the same rig. Store the second material's
            // grey value in the unused vertex alpha, so changing roles does
            // not allocate meshes or recolour the rest of the room.
            let other = if effect == -6 {
                "joker_color"
            } else {
                "joker_plain"
            };
            let pair = self
                .library
                .models
                .get(other)
                .map(|m| build(m, &self.library.palette, Cut::ALL));
            for (i, mesh) in v.iter_mut().enumerate() {
                use bevy::mesh::VertexAttributeValues::{Float32x3, Unorm8x4};
                let same = pair
                    .as_ref()
                    .and_then(|list| list.get(i))
                    .and_then(|other| {
                        let (Some(Float32x3(a)), Some(Float32x3(b))) = (
                            mesh.attribute(Mesh::ATTRIBUTE_POSITION),
                            other.attribute(Mesh::ATTRIBUTE_POSITION),
                        ) else {
                            return None;
                        };
                        if a != b {
                            return None;
                        }
                        let Unorm8x4(c) = other.attribute(voxel::TINT)? else {
                            return None;
                        };
                        Some(c.as_slice())
                    });
                let Some(Unorm8x4(colors)) = mesh.attribute_mut(voxel::TINT) else {
                    continue;
                };
                for (j, rgba) in colors.iter_mut().enumerate() {
                    let alt = same.and_then(|c| c.get(j)).copied().unwrap_or(*rgba);
                    let (paint, mono) = if effect == -6 {
                        (alt, *rgba)
                    } else {
                        (*rgba, alt)
                    };
                    let [r, g, b, _] = mono.map(u32::from);
                    *rgba = [
                        paint[0],
                        paint[1],
                        paint[2],
                        ((54 * r + 183 * g + 19 * b) >> 8) as u8,
                    ];
                }
            }
        }
        let gel = name.starts_with("glob");
        if name == "blast_smoke" || effect != 0 || gel {
            for (i, part) in v.iter_mut().enumerate() {
                if gel && self.library.model(name).parts[i].name != "shell" {
                    continue;
                }
                if let Some(bevy::mesh::VertexAttributeValues::Snorm8x4(values)) =
                    part.attribute_mut(voxel::FACING)
                {
                    for n in values {
                        n[3] = if gel {
                            -4
                        } else if effect != 0 {
                            effect
                        } else {
                            -1
                        };
                    }
                }
            }
        }
        let parts = Arc::new(v.into_iter().map(|m| meshes.add(m)).collect::<Vec<_>>());
        self.meshes.insert(key, parts.clone());
        parts
    }
}
/// A model made of moving parts.
#[derive(Clone)]
pub struct Rig {
    pub root: Entity,
    /// Below the root, for clips that move the whole model.
    body: Entity,
    parts: Vec<Entity>,
    pub model: Arc<Model>,
}

/// Spawns and moves models.
#[derive(SystemParam)]
pub struct Props<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub kit: ResMut<'w, Kit>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    places: Query<'w, 's, &'static mut Transform, Without<Camera3d>>,
    seen: Query<'w, 's, &'static mut Visibility>,
}
impl Props<'_, '_> {
    fn cube(&mut self, mesh: Handle<Mesh>, place: Transform, shadow: bool) -> Entity {
        let material = MeshMaterial3d(self.kit.cubes.clone());
        let mut e = self.commands.spawn((Mesh3d(mesh), material, place));
        if !shadow {
            e.insert(NotShadowCaster);
        }
        e.id()
    }
    pub fn rig(&mut self, name: &str, place: Transform, shadow: bool, effect: i8) -> Rig {
        let model = self.kit.library.model(name).clone();
        let kit = &mut *self.kit;
        let meshes = kit.parts(name, effect, &mut self.meshes);
        let base = (Transform::default(), Visibility::default());
        let body = self.commands.spawn(base.clone()).id();
        let root = self
            .commands
            .spawn((place, Visibility::default()))
            .add_child(body)
            .id();
        let mut parts: Vec<Entity> = vec![];
        for (p, mesh) in model.parts.iter().zip(meshes.iter()) {
            let at = Transform::from_translation(p.joint / voxel::TILE);
            let e = self.cube(mesh.clone(), at, shadow);
            self.commands.entity(e).insert(Visibility::default());
            if name.starts_with("glob") && p.name == "shell" {
                self.commands
                    .entity(e)
                    .insert((MeshMaterial3d(self.kit.shell.clone()), NotShadowCaster));
            }
            let parent = p.parent.map_or(body, |i| parts[i]);
            self.commands.entity(parent).add_child(e);
            parts.push(e);
        }
        Rig {
            root,
            body,
            parts,
            model,
        }
    }
    pub fn put(&mut self, e: Entity, place: Transform) {
        if let Ok(mut old) = self.places.get_mut(e) {
            old.set_if_neq(place);
        } else {
            self.commands.entity(e).insert(place);
        }
    }
    pub fn show(&mut self, e: Entity, shown: bool) {
        let v = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Ok(mut old) = self.seen.get_mut(e) {
            old.set_if_neq(v);
        } else {
            self.commands.entity(e).insert(v);
        }
    }
    pub fn pose(&mut self, rig: &Rig, pose: &Pose) {
        self.put(rig.body, pose.root());
        for (i, &e) in rig.parts.iter().enumerate() {
            let place = pose.part(&rig.model, i);
            if let Some(place) = place {
                self.put(e, place)
            }
            if rig.model.parts[i].hidden {
                self.show(e, place.is_some_and(|p| p.scale.x > 0.01))
            }
        }
    }
    pub fn despawn(&mut self, e: Entity) {
        self.commands.entity(e).despawn()
    }
}

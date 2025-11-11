// Block material system for voxel world
use crate::core::vectors::Vector3D;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlockKind {
    Rock,
    H2O,
    Timber,
    NetherGate,
    Vegetation,
    VolcanicGlass,
    SolarBody,
    Ember,
    Foliage,
    CrimsonRock,
    MoltenRock,
}

#[derive(Debug, Clone, Copy)]
pub struct SurfaceProps {
    pub block_kind: BlockKind,
    pub base_tint: Vector3D,
    pub mirror_factor: f32,
    pub see_through: f32,
    pub refract_idx: f32,
    pub glow: Vector3D,
    pub surface_rough: f32,
}

impl SurfaceProps {
    // Procedural pattern generator
    fn proc_hash(pos: &Vector3D, resolution: f32) -> f32 {
        let px = (pos.x * resolution).floor();
        let py = (pos.y * resolution).floor();
        let pz = (pos.z * resolution).floor();
        
        let hash_val = ((px * 73.0 + py * 37.0 + pz * 17.0) % 100.0).abs();
        hash_val / 100.0
    }
    
    // Volcanic glass appearance
    // Volcanic glass appearance - improved obsidian look
    fn volcanic_glass_appearance(pos: &Vector3D) -> Vector3D {
        let res = 8.0;
        let layer1 = Self::proc_hash(pos, res);
        let layer2 = Self::proc_hash(pos, res * 2.0);
        let layer3 = Self::proc_hash(pos, res * 0.5);
        
        let combined = layer1 * 0.6 + layer2 * 0.25 + layer3 * 0.15;
        
        // More variety in obsidian - dark purples and blacks
        let base_darkness = 0.03;
        let max_brightness = 0.12;
        
        let intensity = base_darkness + combined * (max_brightness - base_darkness);
        
        // Purple-black tint like real obsidian
        let r_chan = intensity * 0.8;
        let g_chan = intensity * 0.6;
        let b_chan = intensity * 1.1;
        
        Vector3D::xyz(
            r_chan.clamp(0.02, 0.15),
            g_chan.clamp(0.01, 0.10),
            b_chan.clamp(0.03, 0.18),
        )
    }
    
    // Timber grain pattern
    fn timber_grain(pos: &Vector3D) -> Vector3D {
        let grain_res = 10.0;
        let grain_pattern = Self::proc_hash(pos, grain_res);
        let grain_detail = Self::proc_hash(pos, grain_res * 1.5);
        
        let vertical_influence = (pos.y * 3.0).sin().abs() * 0.3;
        let combined_grain = grain_pattern * 0.7 + grain_detail * 0.2 + vertical_influence;
        
        let dark_brown = 0.25;
        let light_brown = 0.45;
        let yellow_tint = 0.15;
        
        let brightness = dark_brown + combined_grain * (light_brown - dark_brown);
        
        Vector3D::xyz(
            brightness,
            brightness * 0.75,
            yellow_tint,
        )
    }
    
    // Crimson rock texture
    fn crimson_rock_appearance(pos: &Vector3D) -> Vector3D {
        let tex_res = 7.0;
        let main_layer = Self::proc_hash(pos, tex_res);
        let detail_layer = Self::proc_hash(pos, tex_res * 1.8);
        let macro_layer = Self::proc_hash(pos, tex_res * 0.6);
        
        let combined_noise = main_layer + detail_layer * 0.5 + macro_layer * 0.3;
        
        let very_dark = 0.15;
        let dark = 0.25;
        let medium = 0.45;
        let bright = 0.65;
        let brownish = 0.35;
        
        let (r_val, g_val, b_val): (f32, f32, f32) = if combined_noise > 0.85 {
            (bright, very_dark * 0.3, very_dark * 0.2)
        } else if combined_noise > 0.65 {
            (medium, very_dark * 0.5, very_dark * 0.3)
        } else if combined_noise > 0.4 {
            (brownish, brownish * 0.4, very_dark * 0.4)
        } else if combined_noise > 0.2 {
            (dark, very_dark * 0.6, very_dark * 0.4)
        } else {
            (very_dark, very_dark * 0.4, very_dark * 0.3)
        };
        
        Vector3D::xyz(
            r_val.clamp(0.1, 0.7),
            g_val.clamp(0.02, 0.2),
            b_val.clamp(0.01, 0.15),
        )
    }
    
    // Molten rock pattern
    fn molten_rock_appearance(pos: &Vector3D) -> Vector3D {
        let texture_scale = 6.0;
        let noise1 = Self::proc_hash(pos, texture_scale);
        let noise2 = Self::proc_hash(pos, texture_scale * 1.5);
        let noise3 = Self::proc_hash(pos, texture_scale * 0.7);
        
        let total_noise = noise1 + noise2 * 0.5 + noise3 * 0.3;
        
        let cooled = 0.2;
        let warm = 0.4;
        let hot = 0.65;
        let very_hot = 0.85;
        let molten = 0.95;
        
        let (red, green, blue): (f32, f32, f32) = match () {
            _ if total_noise > 0.92 => (molten, molten * 0.9, cooled * 0.1),
            _ if total_noise > 0.75 => (very_hot, very_hot * 0.6, cooled * 0.15),
            _ if total_noise > 0.5 => (hot, hot * 0.5, cooled * 0.2),
            _ if total_noise > 0.25 => (warm, warm * 0.4, cooled * 0.25),
            _ => (cooled, cooled * 0.3, cooled * 0.3),
        };
        
        Vector3D::xyz(
            red.clamp(0.2, 1.0),
            green.clamp(0.1, 0.95),
            blue.clamp(0.0, 0.3),
        )
    }
    
    // Block type constructors
    pub fn rock() -> Self {
        SurfaceProps {
            block_kind: BlockKind::Rock,
            base_tint: Vector3D::uniform(1.0),
            mirror_factor: 0.1,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::origin(),
            surface_rough: 0.8,
        }
    }

    pub fn timber() -> Self {
        SurfaceProps {
            block_kind: BlockKind::Timber,
            base_tint: Vector3D::xyz(0.35, 0.25, 0.15),
            mirror_factor: 0.02,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::origin(),
            surface_rough: 0.95,
        }
    }

    pub fn nether_gate() -> Self {
        SurfaceProps {
            block_kind: BlockKind::NetherGate,
            base_tint: Vector3D::xyz(0.5, 0.2, 0.8),
            mirror_factor: 0.3,
            see_through: 0.2,
            refract_idx: 1.2,
            glow: Vector3D::xyz(1.0, 0.3, 2.0),
            surface_rough: 0.2,
        }
    }

    pub fn volcanic_glass() -> Self {
        SurfaceProps {
            block_kind: BlockKind::VolcanicGlass,
            base_tint: Vector3D::xyz(0.08, 0.05, 0.12),
            mirror_factor: 0.4,  // More reflective like real obsidian
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::origin(),
            surface_rough: 0.15,  // Smoother surface for glass-like appearance
        }
    }

    pub fn solar_body() -> Self {
        SurfaceProps {
            block_kind: BlockKind::SolarBody,
            base_tint: Vector3D::xyz(1.0, 0.9, 0.7),
            mirror_factor: 0.0,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::xyz(5.0, 4.0, 2.0),
            surface_rough: 1.0,
        }
    }

    pub fn ember() -> Self {
        SurfaceProps {
            block_kind: BlockKind::Ember,
            base_tint: Vector3D::xyz(1.0, 0.6, 0.1),
            mirror_factor: 0.0,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::xyz(3.0, 1.5, 0.3),
            surface_rough: 1.0,
        }
    }

    pub fn crimson_rock() -> Self {
        SurfaceProps {
            block_kind: BlockKind::CrimsonRock,
            base_tint: Vector3D::xyz(0.4, 0.1, 0.08),
            mirror_factor: 0.05,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::origin(),
            surface_rough: 0.95,
        }
    }

    pub fn molten_rock() -> Self {
        SurfaceProps {
            block_kind: BlockKind::MoltenRock,
            base_tint: Vector3D::xyz(1.0, 0.5, 0.1),
            mirror_factor: 0.3,
            see_through: 0.0,
            refract_idx: 1.0,
            glow: Vector3D::xyz(3.0, 1.5, 0.3),
            surface_rough: 0.7,
        }
    }

    // Animate block properties over time
    pub fn with_animation(&self, clock: f32, location: &Vector3D) -> SurfaceProps {
        let mut animated = *self;
        
        match self.block_kind {
            BlockKind::H2O => {
                let flow1 = (clock * 0.7 + location.x * 0.4 + location.z * 0.3).sin() * 0.1;
                let flow2 = (clock * 0.5 + location.x * 0.3 + location.z * 0.5).cos() * 0.08;
                
                animated.base_tint = Vector3D::xyz(
                    (0.2 + flow1 * 0.05).clamp(0.1, 0.3),
                    (0.6 + flow2 * 0.1).clamp(0.5, 0.7),
                    (1.0 + (flow1 + flow2) * 0.05).clamp(0.9, 1.0),
                );
                
                animated.mirror_factor = 0.6 + (clock * 0.8 + location.x).sin() * 0.1;
            }
            BlockKind::NetherGate => {
                let swirl_x = (clock * 1.5 + location.y * 2.0).sin() * 0.15;
                let swirl_y = (clock * 1.2 + location.x * 1.5).cos() * 0.12;
                
                animated.base_tint = Vector3D::xyz(
                    (0.5 + swirl_x).clamp(0.3, 0.7),
                    (0.2 + swirl_y * 0.5).clamp(0.1, 0.4),
                    (0.8 + swirl_x * 0.3).clamp(0.6, 1.0),
                );
                
                let pulse = 1.0 + (clock * 2.0).sin() * 0.3;
                animated.glow = Vector3D::xyz(1.0 * pulse, 0.3 * pulse, 2.0 * pulse);
            }
            BlockKind::Vegetation => {
                let grass_sway = (clock * 1.2 + location.x * 0.5).sin() * 0.03;
                animated.base_tint = Vector3D::xyz(
                    (0.25 + grass_sway * 0.1).clamp(0.2, 0.3),
                    (0.65 + grass_sway * 0.05).clamp(0.6, 0.7),
                    (0.25 + grass_sway * 0.08).clamp(0.2, 0.3),
                );
            }
            BlockKind::Ember => {
                let flicker = (clock * 8.0 + location.x * 3.0 + location.y * 2.0).sin().abs();
                let intensity_mod = 0.7 + flicker * 0.3;
                animated.glow = Vector3D::xyz(3.0 * intensity_mod, 1.5 * intensity_mod, 0.3 * intensity_mod);
            }
            BlockKind::Foliage => {
                let wind = (clock * 0.8 + location.x * 0.3).sin() * 0.02;
                animated.base_tint = Vector3D::xyz(
                    (0.2 + wind * 0.1).clamp(0.15, 0.25),
                    (0.5 + wind * 0.05).clamp(0.45, 0.55),
                    (0.2 + wind * 0.08).clamp(0.15, 0.25),
                );
            }
            BlockKind::Timber => {
                let timber_appear = Self::timber_grain(location);
                let micro_shift = (clock * 0.1 + location.x * 0.05).sin() * 0.01;
                
                animated.base_tint = Vector3D::xyz(
                    (timber_appear.x + micro_shift * 0.02).clamp(0.1, 1.0),
                    (timber_appear.y + micro_shift * 0.015).clamp(0.05, 0.95),
                    (timber_appear.z + micro_shift * 0.01).clamp(0.03, 0.8),
                );
                
                let grain_var = Self::proc_hash(location, 8.0);
                animated.mirror_factor = 0.01 + grain_var * 0.03;
            }
            BlockKind::SolarBody => {
                let heartbeat = (clock * 2.0).sin() * 0.2 + 1.0;
                animated.glow = Vector3D::xyz(8.0 * heartbeat, 6.0 * heartbeat, 4.0 * heartbeat);
            }
            BlockKind::CrimsonRock => {
                let rock_tex = Self::crimson_rock_appearance(location);
                let thermal_pulse = (clock * 0.5 + location.x * 0.2 + location.z * 0.15).sin() * 0.02;
                
                animated.base_tint = Vector3D::xyz(
                    (rock_tex.x + thermal_pulse * 0.1).clamp(0.1, 0.8),
                    (rock_tex.y + thermal_pulse * 0.05).clamp(0.02, 0.25),
                    (rock_tex.z + thermal_pulse * 0.03).clamp(0.01, 0.2),
                );
                
                let texture_var = Self::proc_hash(location, 7.0);
                animated.mirror_factor = 0.03 + texture_var * 0.05;
            }
            BlockKind::VolcanicGlass => {
                // Apply procedural obsidian texture
                let glass_tex = Self::volcanic_glass_appearance(location);
                
                animated.base_tint = glass_tex;
                
                // Vary reflectivity based on texture pattern
                let pattern_var = Self::proc_hash(location, 8.0);
                animated.mirror_factor = 0.35 + pattern_var * 0.15;
            }
            BlockKind::MoltenRock => {
                let lava_tex = Self::molten_rock_appearance(location);
                
                let drift_x = (clock * 2.0 + location.x * 0.5).sin() * 0.08;
                let drift_z = (clock * 1.5 + location.z * 0.6).cos() * 0.06;
                
                let bubbling = ((clock * 3.0 + location.x * 1.2 + location.z * 0.9).sin() * 
                               (clock * 2.5 + location.x * 0.8 + location.z * 1.1).cos()).abs() * 0.15;
                
                let heat_wave = 0.9 + (clock * 1.8 + location.x * 0.3).sin() * 0.1;
                
                animated.base_tint = Vector3D::xyz(
                    (lava_tex.x + drift_x + bubbling).clamp(0.3, 1.0),
                    (lava_tex.y + drift_z + bubbling * 0.7).clamp(0.15, 0.95),
                    (lava_tex.z + bubbling * 0.3).clamp(0.0, 0.35),
                );
                
                animated.glow = Vector3D::xyz(
                    3.5 * heat_wave,
                    1.8 * heat_wave,
                    0.4 * heat_wave,
                );
                
                animated.mirror_factor = 0.08 + bubbling * 0.12;
            }
            _ => {}
        }
        
        animated
    }
}

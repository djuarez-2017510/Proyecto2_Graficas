// Atmospheric rendering and celestial mechanics
use crate::core::vectors::Vector3D;

const TWO_PI: f32 = std::f32::consts::PI * 2.0;
const NIGHT_PHASE: f32 = 0.0;
const DAWN_PHASE: f32 = 0.25;
const ZENITH_PHASE: f32 = 0.5;
const TWILIGHT_PHASE: f32 = 0.75;

// Atmospheric color definitions
struct AtmosphericColors {
    deep_night: Vector3D,
    morning_glow: Vector3D,
    high_noon: Vector3D,
    evening_glow: Vector3D,
}

impl AtmosphericColors {
    fn standard() -> Self {
        Self {
            deep_night: Vector3D::xyz(0.01, 0.01, 0.05),
            morning_glow: Vector3D::xyz(0.6, 0.3, 0.2),
            high_noon: Vector3D::xyz(0.5, 0.7, 1.0),
            evening_glow: Vector3D::xyz(0.8, 0.4, 0.2),
        }
    }
}

/// Sky rendering system with dynamic day/night cycle
pub struct AtmosphericRenderer {
    temporal_offset: f32,
    auto_advance: bool,
    time_multiplier: f32,
}

impl AtmosphericRenderer {
    pub fn initialize() -> Self {
        Self {
            temporal_offset: 0.5,
            auto_advance: true,
            time_multiplier: 0.01,
        }
    }
    
    pub fn advance_time(&mut self, dt: f32) {
        if !self.auto_advance {
            return;
        }
        
        self.temporal_offset += self.time_multiplier * dt;
        
        // Wrap around cycle
        if self.temporal_offset >= 1.0 {
            self.temporal_offset -= 1.0;
        }
    }
    
    /// Get current temporal offset for synchronization
    pub fn get_temporal_offset(&self) -> f32 {
        self.temporal_offset
    }
    
    /// Calculate sky color for a given viewing direction
    pub fn sample_sky(&self, ray_dir: Vector3D) -> Vector3D {
        let colors = AtmosphericColors::standard();
        let base_tint = self.calculate_phase_color(&colors);
        
        // Vertical gradient effect
        let altitude_influence = ray_dir.y.abs();
        let gradient_tint = base_tint * (0.6 + altitude_influence * 0.4);
        
        // Night sky stars
        let stellar_contrib = self.render_stars(ray_dir);
        
        gradient_tint + Vector3D::uniform(stellar_contrib)
    }
    
    fn calculate_phase_color(&self, colors: &AtmosphericColors) -> Vector3D {
        let t = self.temporal_offset;
        
        match t {
            x if x < DAWN_PHASE => {
                // Midnight to sunrise
                let ratio = x / DAWN_PHASE;
                Self::mix_colors(colors.deep_night, colors.morning_glow, ratio)
            }
            x if x < ZENITH_PHASE => {
                // Sunrise to noon
                let ratio = (x - DAWN_PHASE) / (ZENITH_PHASE - DAWN_PHASE);
                Self::mix_colors(colors.morning_glow, colors.high_noon, ratio)
            }
            x if x < TWILIGHT_PHASE => {
                // Noon to sunset
                let ratio = (x - ZENITH_PHASE) / (TWILIGHT_PHASE - ZENITH_PHASE);
                Self::mix_colors(colors.high_noon, colors.evening_glow, ratio)
            }
            _ => {
                // Sunset to midnight
                let ratio = (t - TWILIGHT_PHASE) / (1.0 - TWILIGHT_PHASE);
                Self::mix_colors(colors.evening_glow, colors.deep_night, ratio)
            }
        }
    }
    
    fn mix_colors(from: Vector3D, to: Vector3D, amount: f32) -> Vector3D {
        from * (1.0 - amount) + to * amount
    }
    
    /// Calculate solar position in sky
    pub fn solar_direction(&self) -> Vector3D {
        let angle = self.temporal_offset * TWO_PI;
        Vector3D::xyz(angle.cos(), angle.sin(), 0.3).unit()
    }
    
    /// Get solar illumination color
    pub fn solar_tint(&self) -> Vector3D {
        let t = self.temporal_offset;
        
        if t < DAWN_PHASE || t > TWILIGHT_PHASE {
            Vector3D::origin()  // No sun at night
        } else if t < 0.4 {
            Vector3D::xyz(1.0, 0.6, 0.3)  // Warm morning
        } else if t < 0.6 {
            Vector3D::xyz(1.0, 1.0, 0.9)  // Bright noon
        } else {
            Vector3D::xyz(1.0, 0.5, 0.2)  // Red evening
        }
    }
    
    /// Get solar brightness level
    pub fn solar_power(&self) -> f32 {
        let t = self.temporal_offset;
        
        if t < 0.2 || t > 0.8 {
            0.0
        } else if t < 0.3 {
            (t - 0.2) * 10.0
        } else if t < 0.7 {
            1.0
        } else {
            (0.8 - t) * 10.0
        }
    }
    
    /// Check if ray hits sun disk
    pub fn solar_hit(&self, ray_dir: Vector3D) -> Vector3D {
        let sun_dir = self.solar_direction();
        let sun_color = self.solar_tint();
        let sun_power = self.solar_power();
        
        let alignment = ray_dir.dot_product(&sun_dir);
        
        if alignment > 0.9995 {
            sun_color * sun_power * 10.0
        } else {
            Vector3D::origin()
        }
    }
    
    /// Render star field at night
    fn render_stars(&self, dir: Vector3D) -> f32 {
        // Calculate night darkness
        let darkness = if self.temporal_offset < 0.3 {
            (0.3 - self.temporal_offset) * 3.0
        } else if self.temporal_offset > 0.7 {
            (self.temporal_offset - 0.7) * 3.0
        } else {
            0.0
        };
        
        if darkness <= 0.0 {
            return 0.0;
        }
        
        // Procedural star noise
        let noise = ((dir.x * 100.0).sin() * 
                    (dir.y * 100.0).cos() * 
                    (dir.z * 100.0).sin()).abs();
        
        if noise > 0.98 {
            darkness * 0.5
        } else {
            0.0
        }
    }
}

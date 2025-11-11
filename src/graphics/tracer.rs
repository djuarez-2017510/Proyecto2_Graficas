// Ray tracing engine - path tracer implementation
use crate::{
    core::vectors::{Vector3D, RayLine},
    controls::Viewport,
    world::{nether_biome::NetherWorld, atmosphere::AtmosphericRenderer},
};
use rayon::prelude::*;

const IMAGE_W: usize = 200;
const IMAGE_H: usize = 150;
const MAX_BOUNCES: i32 = 6;

pub struct PathTracer;

impl PathTracer {
    pub fn create() -> Self {
        PathTracer
    }
    
    pub fn compute_frame(
        &self,
        buffer: &mut [u8],
        world: &NetherWorld,
        view: &Viewport,
        sky: &AtmosphericRenderer,
        frame_rate: f32,
    ) {
        // Parallel pixel processing
        let optimal_chunk = (IMAGE_W * IMAGE_H) / (std::thread::available_parallelism().unwrap().get() * 4);
        let chunk_count = optimal_chunk.max(1).min(1024);
        
        buffer.par_chunks_exact_mut(4)
            .with_min_len(chunk_count)
            .enumerate()
            .for_each(|(idx, rgba)| {
                let px = idx % IMAGE_W;
                let py = idx / IMAGE_W;
                
                let radiance = self.calculate_pixel(px, py, world, view, sky);
                
                // Gamma correction and clamping
                let r_byte = (radiance.x.clamp(0.0, 1.0).sqrt() * 255.0) as u8;
                let g_byte = (radiance.y.clamp(0.0, 1.0).sqrt() * 255.0) as u8;
                let b_byte = (radiance.z.clamp(0.0, 1.0).sqrt() * 255.0) as u8;
                
                rgba[0] = r_byte;
                rgba[1] = g_byte;
                rgba[2] = b_byte;
                rgba[3] = 255;
            });
        
        // Overlay FPS display
        self.overlay_fps(buffer, frame_rate);
    }
    
    fn calculate_pixel(
        &self,
        px: usize,
        py: usize,
        world: &NetherWorld,
        view: &Viewport,
        sky: &AtmosphericRenderer,
    ) -> Vector3D {
        let viewing_ray = view.generate_ray(
            px as f32 + 0.5,
            (IMAGE_H - 1 - py) as f32 + 0.5,
            IMAGE_W as f32,
            IMAGE_H as f32,
        );
        
        self.cast_ray(&viewing_ray, MAX_BOUNCES, world, sky)
    }
    
    fn cast_ray(
        &self,
        ray: &RayLine,
        bounces_left: i32,
        world: &NetherWorld,
        sky: &AtmosphericRenderer,
    ) -> Vector3D {
        if bounces_left <= 0 {
            return Vector3D::origin();
        }

        let collision = world.find_nearest_collision(ray);
        if !collision.did_hit {
            // Ray escaped to sky
            let sky_radiance = sky.sample_sky(ray.dir);
            let solar_radiance = sky.solar_hit(ray.dir);
            return sky_radiance + solar_radiance;
        }

        // Check for emissive materials
        if collision.surface.glow.magnitude() > 0.0 {
            return collision.surface.base_tint * collision.surface.glow;
        }

        let mut accumulated_light = world.ambient_glow * collision.surface.base_tint;

        // Solar illumination
        let solar_dir = sky.solar_direction();
        let solar_strength = sky.solar_power();
        let solar_color = sky.solar_tint();
        
        if solar_strength > 0.0 {
            let shadow_check = RayLine::create(
                collision.impact_pos + collision.surf_normal * 0.001,
                solar_dir,
            );
            let shadow_result = world.find_nearest_collision(&shadow_check);
            
            if !shadow_result.did_hit {
                let solar_factor = solar_dir.dot_product(&collision.surf_normal).max(0.0) * solar_strength;
                accumulated_light = accumulated_light + collision.surface.base_tint * solar_factor * solar_color;
            }
        }

        // Artificial light sources
        for light_src in &world.light_sources {
            let dir_to_light = (light_src.pos - collision.impact_pos).unit();
            let dist_to_light = (light_src.pos - collision.impact_pos).magnitude();
            
            // Inverse square attenuation
            let attenuation = 1.0 / (1.0 + dist_to_light * dist_to_light * 0.1);
            
            // Shadow test
            let shadow_ray = RayLine::create(
                collision.impact_pos + collision.surf_normal * 0.001,
                dir_to_light,
            );
            let shadow_test = world.find_nearest_collision(&shadow_ray);
            
            let is_occluded = shadow_test.did_hit && shadow_test.dist < dist_to_light - 0.01;
            
            if !is_occluded {
                let surface_angle = dir_to_light.dot_product(&collision.surf_normal).max(0.0);
                let light_contrib = light_src.tint * light_src.power * attenuation * surface_angle;
                accumulated_light = accumulated_light + collision.surface.base_tint * light_contrib;
            }
        }

        // Reflections
        if collision.surface.mirror_factor > 0.01 {
            let bounce_dir = ray.dir.bounce(&collision.surf_normal);
            let bounce_ray = RayLine::create(
                collision.impact_pos + collision.surf_normal * 0.001,
                bounce_dir,
            );
            let bounce_color = self.cast_ray(&bounce_ray, bounces_left - 1, world, sky);
            accumulated_light = accumulated_light + bounce_color * collision.surface.mirror_factor;
        }

        // Refractions
        if collision.surface.see_through > 0.01 {
            let refracted_opt = ray.dir.bend(&collision.surf_normal, collision.surface.refract_idx);
            if let Some(refracted_dir) = refracted_opt {
                let refract_ray = RayLine::create(
                    collision.impact_pos - collision.surf_normal * 0.001,
                    refracted_dir,
                );
                let refract_color = self.cast_ray(&refract_ray, bounces_left - 1, world, sky);
                accumulated_light = accumulated_light + refract_color * collision.surface.see_through;
            }
        }

        accumulated_light
    }
    
    fn overlay_fps(&self, buffer: &mut [u8], fps: f32) {
        // Simple FPS digit rendering
        let fps_int = fps as i32;
        let digit_patterns = Self::get_digit_patterns();
        
        let digits = [
            (fps_int / 100) % 10,
            (fps_int / 10) % 10,
            fps_int % 10,
        ];
        
        for (digit_idx, &digit) in digits.iter().enumerate() {
            if digit_idx == 0 && digit == 0 {
                continue; // Skip leading zero
            }
            
            let pattern = digit_patterns[digit as usize];
            let offset_x = 5 + digit_idx * 6;
            let offset_y = 5;
            
            for row in 0..5 {
                for col in 0..5 {
                    if pattern[row] & (1 << (4 - col)) != 0 {
                        let screen_x = offset_x + col;
                        let screen_y = offset_y + row;
                        
                        if screen_x < IMAGE_W && screen_y < IMAGE_H {
                            let pixel_idx = (screen_y * IMAGE_W + screen_x) * 4;
                            buffer[pixel_idx] = 255;
                            buffer[pixel_idx + 1] = 255;
                            buffer[pixel_idx + 2] = 0;
                        }
                    }
                }
            }
        }
    }
    
    fn get_digit_patterns() -> [[u8; 5]; 10] {
        [
            // 0
            [0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
            // 1
            [0b00100, 0b01100, 0b00100, 0b00100, 0b01110],
            // 2
            [0b01110, 0b10001, 0b00010, 0b00100, 0b11111],
            // 3
            [0b11110, 0b00001, 0b01110, 0b00001, 0b11110],
            // 4
            [0b10001, 0b10001, 0b11111, 0b00001, 0b00001],
            // 5
            [0b11111, 0b10000, 0b11110, 0b00001, 0b11110],
            // 6
            [0b01110, 0b10000, 0b11110, 0b10001, 0b01110],
            // 7
            [0b11111, 0b00010, 0b00100, 0b01000, 0b10000],
            // 8
            [0b01110, 0b10001, 0b01110, 0b10001, 0b01110],
            // 9
            [0b01110, 0b10001, 0b01111, 0b00001, 0b01110],
        ]
    }
}

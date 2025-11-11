// Nether world generation and management
use crate::core::vectors::{Vector3D, RayLine};
use crate::world::blocks::SurfaceProps;

// Light source in the world
#[derive(Debug, Clone, Copy)]
pub struct LightSource {
    pub pos: Vector3D,
    pub tint: Vector3D,
    pub power: f32,
}

impl LightSource {
    pub fn place(pos: Vector3D, tint: Vector3D, power: f32) -> Self {
        LightSource { pos, tint, power }
    }
}

// Collision result
#[derive(Debug, Clone, Copy)]
pub struct CollisionData {
    pub did_hit: bool,
    pub dist: f32,
    pub impact_pos: Vector3D,
    pub surf_normal: Vector3D,
    pub surface: SurfaceProps,
}

impl CollisionData {
    pub fn no_hit() -> Self {
        CollisionData {
            did_hit: false,
            dist: f32::INFINITY,
            impact_pos: Vector3D::origin(),
            surf_normal: Vector3D::origin(),
            surface: SurfaceProps::rock(),
        }
    }
}

// Box primitive
#[derive(Debug, Clone, Copy)]
pub struct BoxShape {
    pub origin: Vector3D,
    pub dimensions: Vector3D,
    pub surface: SurfaceProps,
}

impl BoxShape {
    pub fn place(origin: Vector3D, dimensions: Vector3D, surface: SurfaceProps) -> Self {
        BoxShape { origin, dimensions, surface }
    }

    pub fn test_collision(&self, ray: &RayLine, clock: f32) -> CollisionData {
        let corner_min = self.origin - self.dimensions * 0.5;
        let corner_max = self.origin + self.dimensions * 0.5;

        let inv_direction = Vector3D::xyz(
            1.0 / ray.dir.x,
            1.0 / ray.dir.y,
            1.0 / ray.dir.z,
        );
        
        let tx1 = (corner_min.x - ray.start.x) * inv_direction.x;
        let tx2 = (corner_max.x - ray.start.x) * inv_direction.x;
        let ty1 = (corner_min.y - ray.start.y) * inv_direction.y;
        let ty2 = (corner_max.y - ray.start.y) * inv_direction.y;
        let tz1 = (corner_min.z - ray.start.z) * inv_direction.z;
        let tz2 = (corner_max.z - ray.start.z) * inv_direction.z;

        let t_enter = tx1.min(tx2).max(ty1.min(ty2)).max(tz1.min(tz2));
        let t_exit = tx1.max(tx2).min(ty1.max(ty2)).min(tz1.max(tz2));

        if t_exit < 0.0 || t_enter > t_exit || t_enter < 0.001 {
            return CollisionData::no_hit();
        }

        let collision_t = if t_enter > 0.001 { t_enter } else { t_exit };
        if collision_t < 0.001 {
            return CollisionData::no_hit();
        }

        let collision_point = ray.point_along(collision_t);
        let mut face_normal = Vector3D::origin();

        // Detect which face
        let epsilon = 0.001;
        if (collision_point.x - corner_min.x).abs() < epsilon {
            face_normal = Vector3D::xyz(-1.0, 0.0, 0.0);
        } else if (collision_point.x - corner_max.x).abs() < epsilon {
            face_normal = Vector3D::xyz(1.0, 0.0, 0.0);
        } else if (collision_point.y - corner_min.y).abs() < epsilon {
            face_normal = Vector3D::xyz(0.0, -1.0, 0.0);
        } else if (collision_point.y - corner_max.y).abs() < epsilon {
            face_normal = Vector3D::xyz(0.0, 1.0, 0.0);
        } else if (collision_point.z - corner_min.z).abs() < epsilon {
            face_normal = Vector3D::xyz(0.0, 0.0, -1.0);
        } else if (collision_point.z - corner_max.z).abs() < epsilon {
            face_normal = Vector3D::xyz(0.0, 0.0, 1.0);
        }

        CollisionData {
            did_hit: true,
            dist: collision_t,
            impact_pos: collision_point,
            surf_normal: face_normal,
            surface: self.surface.with_animation(clock, &collision_point),
        }
    }
}

// Sphere primitive
#[derive(Debug, Clone, Copy)]
pub struct SphereShape {
    pub origin: Vector3D,
    pub size: f32,
    pub surface: SurfaceProps,
}

impl SphereShape {
    pub fn place(origin: Vector3D, size: f32, surface: SurfaceProps) -> Self {
        SphereShape { origin, size, surface }
    }

    pub fn test_collision(&self, ray: &RayLine, clock: f32) -> CollisionData {
        let offset = ray.start - self.origin;
        let a = ray.dir.dot_product(&ray.dir);
        let b = 2.0 * offset.dot_product(&ray.dir);
        let c = offset.dot_product(&offset) - self.size * self.size;
        let delta = b * b - 4.0 * a * c;

        if delta < 0.0 {
            return CollisionData::no_hit();
        }

        let sqrt_delta = delta.sqrt();
        let solution1 = (-b - sqrt_delta) / (2.0 * a);
        let solution2 = (-b + sqrt_delta) / (2.0 * a);

        let collision_t = if solution1 > 0.001 {
            solution1
        } else if solution2 > 0.001 {
            solution2
        } else {
            return CollisionData::no_hit();
        };

        let collision_point = ray.point_along(collision_t);
        let face_normal = (collision_point - self.origin).unit();

        CollisionData {
            did_hit: true,
            dist: collision_t,
            impact_pos: collision_point,
            surf_normal: face_normal,
            surface: self.surface.with_animation(clock, &collision_point),
        }
    }
}

// Main world container
#[derive(Debug, Clone)]
pub struct NetherWorld {
    pub boxes: Vec<BoxShape>,
    pub spheres: Vec<SphereShape>,
    pub light_sources: Vec<LightSource>,
    pub clock: f32,
    pub ambient_glow: Vector3D,
}

impl NetherWorld {
    pub fn generate() -> Self {
        let mut world = NetherWorld {
            boxes: Vec::new(),
            spheres: Vec::new(),
            light_sources: Vec::new(),
            clock: 0.0,
            ambient_glow: Vector3D::xyz(0.2, 0.1, 0.1),
        };

        world.build_terrain();
        world
    }

    // Check if position contains molten rock
    fn has_molten_rock(&self, grid_x: i32, grid_z: i32) -> bool {
        let main_pool = (grid_x >= 2 && grid_x <= 5 && grid_z >= 3 && grid_z <= 5) ||
                        (grid_x >= 3 && grid_x <= 4 && grid_z >= 2 && grid_z <= 6) ||
                        (grid_x >= 1 && grid_x <= 5 && grid_z >= 4 && grid_z <= 4);
        
        let extra_bits = (grid_x == 6 && grid_z >= 3 && grid_z <= 4) ||
                        (grid_x >= 3 && grid_x <= 4 && grid_z == 1) ||
                        (grid_x == 1 && grid_z == 5) ||
                        (grid_x == 5 && grid_z == 6) ||
                        (grid_x == 2 && grid_z == 6) ||
                        (grid_x == 5 && grid_z == 2) ||
                        (grid_x == 0 && grid_z == 4) ||
                        (grid_x == 2 && grid_z == 2) ||
                        (grid_x == 6 && grid_z == 5);
            
        main_pool || extra_bits
    }

    fn build_terrain(&mut self) {
        // Crimson rock foundation
        for gx in -4..5 {
            for gz in -4..5 {
                let has_lava = self.has_molten_rock(gx, gz);
                
                // Base layer
                self.boxes.push(BoxShape::place(
                    Vector3D::xyz(gx as f32 * 2.0, -1.0, gz as f32 * 2.0),
                    Vector3D::xyz(2.0, 0.4, 2.0),
                    SurfaceProps::crimson_rock(),
                ));
                
                // Top layer (skip where lava is)
                if !has_lava {
                    self.boxes.push(BoxShape::place(
                        Vector3D::xyz(gx as f32 * 2.0, -0.7, gz as f32 * 2.0),
                        Vector3D::xyz(2.0, 0.2, 2.0),
                        SurfaceProps::crimson_rock(),
                    ));
                }
            }
        }

        // Molten rock pools
        for gx in -4..5 {
            for gz in -4..5 {
                if self.has_molten_rock(gx, gz) {
                    let lava_location = Vector3D::xyz(gx as f32 * 2.0, -0.7, gz as f32 * 2.0);
                    self.boxes.push(BoxShape::place(
                        lava_location,
                        Vector3D::xyz(2.0, 0.2, 2.0),
                        SurfaceProps::molten_rock(),
                    ));
                    
                    // Add illumination
                    self.light_sources.push(LightSource::place(
                        lava_location + Vector3D::xyz(0.0, 0.5, 0.0),
                        Vector3D::xyz(1.0, 0.5, 0.0),
                        2.5,
                    ));
                }
            }
        }

        // Dimensional gateway (nether portal) - center of world
        for height in 0..5 {
            let h = height as f32;
            // Left column
            self.boxes.push(BoxShape::place(
                Vector3D::xyz(-1.0, h, 0.0),
                Vector3D::xyz(1.0, 1.0, 1.0),
                SurfaceProps::volcanic_glass(),
            ));
            // Right column
            self.boxes.push(BoxShape::place(
                Vector3D::xyz(3.0, h, 0.0),
                Vector3D::xyz(1.0, 1.0, 1.0),
                SurfaceProps::volcanic_glass(),
            ));
        }
        // Top beam
        for width in -1..4 {
            self.boxes.push(BoxShape::place(
                Vector3D::xyz(width as f32, 4.0, 0.0),
                Vector3D::xyz(1.0, 1.0, 1.0),
                SurfaceProps::volcanic_glass(),
            ));
        }
        // Portal interior
        for h in 0..4 {
            for w in 0..3 {
                self.boxes.push(BoxShape::place(
                    Vector3D::xyz(w as f32, h as f32, 0.0),
                    Vector3D::xyz(1.0, 1.0, 0.2),
                    SurfaceProps::nether_gate(),
                ));
            }
        }

        // Volcanic glass towers (replaces trees) - square pillars
        let tower_locations = [
            (-6.0, -6.0),
            (6.0, -6.0),
            (-6.0, 6.0),
            // (6.0, 6.0),  // Removed - this one is in lava
        ];

        for &(tx, tz) in &tower_locations {
            // Check if tower location has lava
            let grid_x = (tx / 2.0_f32).round() as i32;
            let grid_z = (tz / 2.0_f32).round() as i32;
            
            if self.has_molten_rock(grid_x, grid_z) {
                continue; // Skip this tower
            }
            
            // Completely square tower - same width all the way up
            for level in 0..8 {
                self.boxes.push(BoxShape::place(
                    Vector3D::xyz(tx, level as f32, tz),
                    Vector3D::xyz(1.5, 1.0, 1.5),  // Same size for all levels
                    SurfaceProps::volcanic_glass(),
                ));
            }
        }
        
        // Add the sun sphere (will follow sky position)
        // Position will be dynamically calculated based on time
        let sun_distance = 50.0;
        self.spheres.push(SphereShape::place(
            Vector3D::xyz(sun_distance, sun_distance * 0.5, 10.0),
            3.0,  // Sun radius
            SurfaceProps::solar_body(),
        ));
    }

    // Update sun position based on time
    pub fn update_sun_position(&mut self, temporal_offset: f32) {
        if self.spheres.is_empty() {
            return;
        }
        
        let angle = temporal_offset * std::f32::consts::PI * 2.0;
        let sun_distance = 50.0;
        
        // Update sun position to match atmospheric renderer
        self.spheres[0].origin = Vector3D::xyz(
            sun_distance * angle.cos(),
            sun_distance * angle.sin(),
            10.0,
        );
    }

    pub fn find_nearest_collision(&self, ray: &RayLine) -> CollisionData {
        let mut closest = CollisionData::no_hit();

        for box_obj in &self.boxes {
            let collision = box_obj.test_collision(ray, self.clock);
            if collision.did_hit && collision.dist < closest.dist {
                closest = collision;
            }
        }

        for sphere_obj in &self.spheres {
            let collision = sphere_obj.test_collision(ray, self.clock);
            if collision.did_hit && collision.dist < closest.dist {
                closest = collision;
            }
        }

        closest
    }
}

// Módulo de matemáticas vectoriales 3D
use std::ops::{Add, Sub, Mul, Div};

// Vector tridimensional para posiciones y direcciones
#[derive(Debug, Clone, Copy)]
pub struct Vector3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3D {
    // Crea un vector con coordenadas específicas
    pub fn xyz(x: f32, y: f32, z: f32) -> Self {
        Vector3D { x, y, z }
    }

    // Retorna el vector cero
    pub fn origin() -> Self {
        Vector3D::xyz(0.0, 0.0, 0.0)
    }

    // Crea un vector con el mismo valor en todos los ejes
    pub fn uniform(val: f32) -> Self {
        Vector3D::xyz(val, val, val)
    }

    // Producto punto entre dos vectores
    pub fn dot_product(&self, rhs: &Vector3D) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    // Producto cruz entre dos vectores
    pub fn cross_product(&self, rhs: &Vector3D) -> Vector3D {
        Vector3D::xyz(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }

    // Calcula la longitud del vector
    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    // Calcula la longitud al cuadrado
    pub fn magnitude_sq(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    // Retorna el vector normalizado
    pub fn unit(&self) -> Vector3D {
        let mag = self.magnitude();
        if mag > 0.0 {
            *self / mag
        } else {
            Vector3D::origin()
        }
    }

    // Calcula la reflexión sobre una normal
    pub fn bounce(&self, surface_normal: &Vector3D) -> Vector3D {
        *self - *surface_normal * 2.0 * self.dot_product(surface_normal)
    }

    // Calcula la refracción usando ley de Snell
    pub fn bend(&self, surface_normal: &Vector3D, refraction_ratio: f32) -> Option<Vector3D> {
        let cos_incident = -self.dot_product(surface_normal);
        let sin_transmitted_sq = refraction_ratio * refraction_ratio * (1.0 - cos_incident * cos_incident);
        if sin_transmitted_sq >= 1.0 {
            None
        } else {
            let cos_transmitted = (1.0 - sin_transmitted_sq).sqrt();
            Some(*self * refraction_ratio + *surface_normal * (refraction_ratio * cos_incident - cos_transmitted))
        }
    }

    // Interpola linealmente entre dos vectores
    pub fn blend(&self, target: &Vector3D, factor: f32) -> Vector3D {
        *self * (1.0 - factor) + *target * factor
    }
}

// Sobrecarga de operadores aritméticos
impl Add for Vector3D {
    type Output = Vector3D;
    fn add(self, rhs: Vector3D) -> Vector3D {
        Vector3D::xyz(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Vector3D {
    type Output = Vector3D;
    fn sub(self, rhs: Vector3D) -> Vector3D {
        Vector3D::xyz(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Mul<f32> for Vector3D {
    type Output = Vector3D;
    fn mul(self, scalar: f32) -> Vector3D {
        Vector3D::xyz(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

impl Mul<Vector3D> for f32 {
    type Output = Vector3D;
    fn mul(self, vec: Vector3D) -> Vector3D {
        Vector3D::xyz(self * vec.x, self * vec.y, self * vec.z)
    }
}

impl Mul<Vector3D> for Vector3D {
    type Output = Vector3D;
    fn mul(self, rhs: Vector3D) -> Vector3D {
        Vector3D::xyz(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Div<f32> for Vector3D {
    type Output = Vector3D;
    fn div(self, scalar: f32) -> Vector3D {
        Vector3D::xyz(self.x / scalar, self.y / scalar, self.z / scalar)
    }
}

// Estructura para representar un rayo
#[derive(Debug, Clone, Copy)]
pub struct RayLine {
    pub start: Vector3D,
    pub dir: Vector3D,
}

impl RayLine {
    // Crea un rayo con origen y dirección
    pub fn create(start: Vector3D, dir: Vector3D) -> Self {
        RayLine {
            start,
            dir: dir.unit(),
        }
    }

    // Calcula un punto a lo largo del rayo
    pub fn point_along(&self, distance: f32) -> Vector3D {
        self.start + self.dir * distance
    }
}

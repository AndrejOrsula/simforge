use nalgebra::Vector3;
use num_traits::Float;

pub type BoxGeometry<T> = Vector3<T>;
pub type CapsuleGeometry<T> = (T, T);
pub type CylinderGeometry<T> = (T, T);
pub type EllipsoidGeometry<T> = Vector3<T>;
pub type PlaneGeometry<T> = Vector3<T>;
pub type SphereGeometry<T> = T;

pub struct MeshGeometry<T: Float> {
    pub vertices: Vec<Vector3<T>>,
    pub normals: Vec<Vector3<T>>,
    pub faces: Vec<(usize, usize, usize)>,
}

pub enum Geometry<T: Float> {
    Empty,
    Box(BoxGeometry<T>),
    Capsule(CapsuleGeometry<T>),
    Cylinder(CylinderGeometry<T>),
    Ellipsoid(EllipsoidGeometry<T>),
    Mesh(MeshGeometry<T>),
    Plane(PlaneGeometry<T>),
    Sphere(SphereGeometry<T>),
}

//! 2D cross-section meshing and Saint-Venant property evaluation.
pub(crate) mod api;
pub(crate) use api::{Polygon, SectionError, SectionMesh, SectionProperties, evaluate};
mod centroid;
mod inertia;
mod mesh;
mod warping;

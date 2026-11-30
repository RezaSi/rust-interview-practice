use std::fmt;

/// Why a shape couldn't be created.
#[derive(Debug, Clone, PartialEq)]
pub enum ShapeError {
    /// A length that is zero, negative, NaN or infinite.
    InvalidDimension { name: &'static str, value: f64 },
    /// Three sides that break the triangle inequality.
    NotATriangle { a: f64, b: f64, c: f64 },
}

impl fmt::Display for ShapeError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl std::error::Error for ShapeError {}

/// A two-dimensional shape.
pub trait Shape: fmt::Display {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

/// A rectangle with positive width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    /// Creates a rectangle, or explains why the sides are invalid.
    pub fn new(width: f64, height: f64) -> Result<Self, ShapeError> {
        todo!("validate a {width} x {height} rectangle")
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        todo!("area of {self:?}")
    }

    fn perimeter(&self) -> f64 {
        todo!("perimeter of {self:?}")
    }
}

impl fmt::Display for Rectangle {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("format {self:?}")
    }
}

/// A circle with a positive radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    radius: f64,
}

impl Circle {
    /// Creates a circle, or explains why the radius is invalid.
    pub fn new(radius: f64) -> Result<Self, ShapeError> {
        todo!("validate a circle with radius {radius}")
    }

    pub fn radius(&self) -> f64 {
        self.radius
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!("area of {self:?}")
    }

    fn perimeter(&self) -> f64 {
        todo!("circumference of {self:?}")
    }
}

impl fmt::Display for Circle {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("format {self:?}")
    }
}

/// A triangle defined by the lengths of its three sides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    a: f64,
    b: f64,
    c: f64,
}

impl Triangle {
    /// Creates a triangle, or explains why the sides can't form one.
    pub fn new(a: f64, b: f64, c: f64) -> Result<Self, ShapeError> {
        todo!("validate a triangle with sides {a}, {b}, {c}")
    }

    pub fn sides(&self) -> (f64, f64, f64) {
        (self.a, self.b, self.c)
    }
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        todo!("area of {self:?}")
    }

    fn perimeter(&self) -> f64 {
        todo!("perimeter of {self:?}")
    }
}

impl fmt::Display for Triangle {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("format {self:?}")
    }
}

/// The direction to sort in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// One line describing a shape, its area and its perimeter.
pub fn describe(_shape: &dyn Shape) -> String {
    todo!("describe a shape")
}

/// The sum of the areas of all shapes.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!("add up the areas of {} shapes", shapes.len())
}

/// The shape with the largest area, or `None` for no shapes.
pub fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape> {
    todo!("find the largest of {} shapes", shapes.len())
}

/// The shapes ordered by area. Shapes with equal areas keep their original order.
pub fn sorted_by_area(shapes: &[Box<dyn Shape>], order: SortOrder) -> Vec<&dyn Shape> {
    todo!("sort {} shapes, {order:?}", shapes.len())
}

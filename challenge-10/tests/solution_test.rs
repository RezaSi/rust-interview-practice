use std::f64::consts::PI;
use std::fmt;

use challenge_10::{
    Circle, Rectangle, Shape, ShapeError, SortOrder, Triangle, describe, largest, sorted_by_area,
    total_area,
};

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-9
}

fn assert_close(actual: f64, expected: f64) {
    assert!(close(actual, expected), "expected {expected}, got {actual}");
}

/// The three shapes from the README: areas 15, 16π (about 50.27) and 6.
fn sample_shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Rectangle::new(5.0, 3.0).unwrap()),
        Box::new(Circle::new(4.0).unwrap()),
        Box::new(Triangle::new(3.0, 4.0, 5.0).unwrap()),
    ]
}

fn assert_areas<'a>(shapes: impl IntoIterator<Item = &'a dyn Shape>, expected: &[f64]) {
    let actual: Vec<f64> = shapes.into_iter().map(|s| s.area()).collect();
    assert_eq!(actual.len(), expected.len(), "got areas {actual:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!(close(*a, *e), "expected areas {expected:?}, got {actual:?}");
    }
}

/// A shape this crate has never heard of.
struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }

    fn perimeter(&self) -> f64 {
        4.0 * self.0
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Square {}", self.0)
    }
}

#[test]
fn rectangle_keeps_its_sides() {
    let rect = Rectangle::new(5.0, 3.0).unwrap();
    assert_eq!((rect.width(), rect.height()), (5.0, 3.0));
}

#[test]
fn rectangle_rejects_invalid_sides() {
    assert_eq!(
        Rectangle::new(0.0, 3.0),
        Err(ShapeError::InvalidDimension {
            name: "width",
            value: 0.0
        })
    );
    assert_eq!(
        Rectangle::new(5.0, -2.0),
        Err(ShapeError::InvalidDimension {
            name: "height",
            value: -2.0
        })
    );
}

#[test]
fn circle_rejects_invalid_radius() {
    assert!(Circle::new(4.0).is_ok());
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(
                Circle::new(radius),
                Err(ShapeError::InvalidDimension { name: "radius", .. })
            ),
            "radius {radius} should be rejected"
        );
    }
}

#[test]
fn triangle_sides_must_satisfy_the_triangle_inequality() {
    assert!(Triangle::new(3.0, 4.0, 5.0).is_ok());
    assert_eq!(
        Triangle::new(1.0, 2.0, 3.0),
        Err(ShapeError::NotATriangle {
            a: 1.0,
            b: 2.0,
            c: 3.0
        }),
        "a flat triangle has no area"
    );
    assert!(matches!(
        Triangle::new(10.0, 1.0, 1.0),
        Err(ShapeError::NotATriangle { .. })
    ));
    assert!(matches!(
        Triangle::new(3.0, 0.0, 3.0),
        Err(ShapeError::InvalidDimension { name: "b", .. })
    ));
}

#[test]
fn rectangle_area_and_perimeter() {
    let rect = Rectangle::new(5.0, 3.0).unwrap();
    assert_close(rect.area(), 15.0);
    assert_close(rect.perimeter(), 16.0);

    let rect = Rectangle::new(2.5, 4.0).unwrap();
    assert_close(rect.area(), 10.0);
    assert_close(rect.perimeter(), 13.0);
}

#[test]
fn circle_area_and_circumference() {
    let circle = Circle::new(4.0).unwrap();
    assert_close(circle.area(), 16.0 * PI);
    assert_close(circle.perimeter(), 8.0 * PI);

    let unit = Circle::new(1.0).unwrap();
    assert_close(unit.area(), PI);
}

#[test]
fn triangle_area_uses_herons_formula() {
    assert_close(Triangle::new(3.0, 4.0, 5.0).unwrap().area(), 6.0);
    assert_close(Triangle::new(5.0, 5.0, 6.0).unwrap().area(), 12.0);
    assert_close(Triangle::new(2.0, 2.0, 2.0).unwrap().area(), 3.0_f64.sqrt());
    assert_close(Triangle::new(3.0, 4.0, 5.0).unwrap().perimeter(), 12.0);
}

#[test]
fn shapes_display_their_dimensions() {
    assert_eq!(
        Rectangle::new(5.0, 3.0).unwrap().to_string(),
        "Rectangle 5 x 3"
    );
    assert_eq!(
        Rectangle::new(2.5, 4.0).unwrap().to_string(),
        "Rectangle 2.5 x 4"
    );
    assert_eq!(
        Circle::new(4.0).unwrap().to_string(),
        "Circle with radius 4"
    );
    assert_eq!(
        Triangle::new(3.0, 4.0, 5.0).unwrap().to_string(),
        "Triangle with sides 3, 4, 5"
    );
}

#[test]
fn describe_shows_area_and_perimeter() {
    assert_eq!(
        describe(&Rectangle::new(5.0, 3.0).unwrap()),
        "Rectangle 5 x 3: area 15.00, perimeter 16.00"
    );
    assert_eq!(
        describe(&Circle::new(1.0).unwrap()),
        "Circle with radius 1: area 3.14, perimeter 6.28"
    );
}

#[test]
fn total_area_of_mixed_shapes() {
    assert_close(total_area(&sample_shapes()), 15.0 + 16.0 * PI + 6.0);
    assert_close(total_area(&[]), 0.0);
}

#[test]
fn largest_shape() {
    let shapes = sample_shapes();
    let biggest = largest(&shapes).expect("there are shapes");
    assert_close(biggest.area(), 16.0 * PI);
    assert!(largest(&[]).is_none());
}

#[test]
fn largest_returns_the_first_of_equal_shapes() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rectangle::new(1.0, 1.0).unwrap()),
        Box::new(Rectangle::new(2.0, 8.0).unwrap()),
        Box::new(Rectangle::new(4.0, 4.0).unwrap()),
    ];

    let biggest = largest(&shapes).unwrap();

    assert_eq!(biggest.to_string(), "Rectangle 2 x 8");
}

#[test]
fn sort_by_area_ascending_and_descending() {
    let shapes = sample_shapes();

    let ascending = sorted_by_area(&shapes, SortOrder::Ascending);
    let descending = sorted_by_area(&shapes, SortOrder::Descending);

    assert_areas(ascending, &[6.0, 15.0, 16.0 * PI]);
    assert_areas(descending, &[16.0 * PI, 15.0, 6.0]);
    // Sorting returns references; the input stays as it was.
    assert_areas(shapes.iter().map(|s| s.as_ref()), &[15.0, 16.0 * PI, 6.0]);
}

#[test]
fn equal_areas_keep_their_original_order() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rectangle::new(2.0, 8.0).unwrap()),
        Box::new(Rectangle::new(1.0, 1.0).unwrap()),
        Box::new(Rectangle::new(4.0, 4.0).unwrap()),
        Box::new(Rectangle::new(8.0, 2.0).unwrap()),
    ];
    let names =
        |sorted: Vec<&dyn Shape>| -> Vec<String> { sorted.iter().map(|s| s.to_string()).collect() };

    assert_eq!(
        names(sorted_by_area(&shapes, SortOrder::Ascending)),
        [
            "Rectangle 1 x 1",
            "Rectangle 2 x 8",
            "Rectangle 4 x 4",
            "Rectangle 8 x 2"
        ]
    );
    assert_eq!(
        names(sorted_by_area(&shapes, SortOrder::Descending)),
        [
            "Rectangle 2 x 8",
            "Rectangle 4 x 4",
            "Rectangle 8 x 2",
            "Rectangle 1 x 1"
        ]
    );
}

#[test]
fn works_with_shapes_defined_elsewhere() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Square(3.0)),
        Box::new(Rectangle::new(2.0, 2.0).unwrap()),
    ];

    assert_close(total_area(&shapes), 13.0);
    assert_eq!(largest(&shapes).unwrap().to_string(), "Square 3");
    assert_eq!(
        describe(&Square(2.0)),
        "Square 2: area 4.00, perimeter 8.00"
    );
}

#[test]
fn errors_have_readable_messages() {
    assert_eq!(
        ShapeError::InvalidDimension {
            name: "width",
            value: -2.0
        }
        .to_string(),
        "width must be a positive, finite number, got -2"
    );
    assert_eq!(
        ShapeError::NotATriangle {
            a: 1.0,
            b: 2.0,
            c: 3.0
        }
        .to_string(),
        "sides 1, 2, 3 can't form a triangle"
    );
}

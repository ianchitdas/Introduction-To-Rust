use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn calculate_area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => PI * radius * radius,
        Shape::Rectangle(width, height) => width * height,
    }
}

fn main() {
    let circle = Shape::Circle(3.0);
    let rect = Shape::Rectangle(4.0, 5.0);

    println!("Circle area: {:.2}", calculate_area(&circle));
    println!("Rectangle area: {:.2}", calculate_area(&rect));
}


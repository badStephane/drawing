use raster::{Color, Image};
use rand::Rng;
use std::f64::consts::PI;

pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color {
        let mut rng = rand::thread_rng();
        let r = rng.gen_range(0..=255);
        let g = rng.gen_range(0..=255);
        let b = rng.gen_range(0..=255);
        Color::rgb(r, g, b)
    }
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

#[derive(Debug, Clone)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(max_width: i32, max_height: i32) -> Self {
        let mut rng = rand::thread_rng();
        let x = rng.gen_range(0..max_width);
        let y = rng.gen_range(0..max_height);
        Self { x, y }
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color());
    }
}

#[derive(Debug)]
pub struct Line {
    start: Point,
    end: Point,
}

impl Line {
    pub fn new(start: &Point, end: &Point) -> Self {
        Self {
            start: start.clone(),
            end: end.clone(),
        }
    }

    pub fn random(max_width: i32, max_height: i32) -> Self {
        let start = Point::random(max_width, max_height);
        let end = Point::random(max_width, max_height);
        Self { start, end }
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        let color = self.color();
        let dx = (self.end.x - self.start.x).abs();
        let dy = (self.end.y - self.start.y).abs();
        let sx = if self.start.x < self.end.x { 1 } else { -1 };
        let sy = if self.start.y < self.end.y { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = self.start.x;
        let mut y = self.start.y;

        loop {
            image.display(x, y, color.clone());

            if x == self.end.x && y == self.end.y {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }
}

#[derive(Debug)]
pub struct Triangle {
    p1: Point,
    p2: Point,
    p3: Point,
}

impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self {
            p1: p1.clone(),
            p2: p2.clone(),
            p3: p3.clone(),
        }
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        Line::new(&self.p1, &self.p2).draw(image);
        Line::new(&self.p2, &self.p3).draw(image);
        Line::new(&self.p3, &self.p1).draw(image);
    }
}

#[derive(Debug)]
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    pub fn new(top_left: &Point, bottom_right: &Point) -> Self {
        Self {
            top_left: top_left.clone(),
            bottom_right: bottom_right.clone(),
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let bottom_left = Point::new(self.top_left.x, self.bottom_right.y);
        let top_right = Point::new(self.bottom_right.x, self.top_left.y);

        Line::new(&self.top_left, &top_right).draw(image);
        Line::new(&top_right, &self.bottom_right).draw(image);
        Line::new(&self.bottom_right, &bottom_left).draw(image);
        Line::new(&bottom_left, &self.top_left).draw(image);
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Circle {
    center: Point,
    radius: i32,
}
#[allow(dead_code)]
impl Circle {
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: center.clone(),
            radius,
        }
    }

    pub fn random(max_width: i32, max_height: i32) -> Self {
        let center = Point::random(max_width, max_height);
        let mut rng = rand::thread_rng();
        let radius = rng.gen_range(1..=100);  // limiting radius for better visibility
        Self { center, radius }
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let color = self.color();
        let r2 = self.radius * self.radius;
        let cx = self.center.x;
        let cy = self.center.y;

        for x in -self.radius..=self.radius {
            for y in -self.radius..=self.radius {
                let dist = x * x + y * y;
                if dist <= r2 && dist >= r2 - 2 * self.radius {
                    image.display(cx + x, cy + y, color.clone());
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct Pentagon {
    vertices: Vec<Point>,
}

impl Pentagon {
    pub fn new(center: &Point, radius: i32) -> Self {
        let mut vertices = Vec::new();
        for i in 0..5 {
            let angle = 2.0 * PI * (i as f64) / 5.0;
            let x = center.x + (radius as f64 * angle.cos()) as i32;
            let y = center.y + (radius as f64 * angle.sin()) as i32;
            vertices.push(Point::new(x, y));
        }
        Self { vertices }
    }
}

impl Drawable for Pentagon {
    fn draw(&self, image: &mut Image) {
        for i in 0..5 {
            let start = &self.vertices[i];
            let end = &self.vertices[(i + 1) % 5];
            Line::new(start, end).draw(image);
        }
    }
}

#[derive(Debug)]
pub struct Cube {
    vertices: Vec<Point>,
}

impl Cube {
    pub fn new(center: &Point, size: i32) -> Self {
        let mut vertices = Vec::new();
        let half_size = size / 2;

        for &_z in &[-1, 1] {
            for &x in &[-1, 1] {
                for &y in &[-1, 1] {
                    vertices.push(Point::new(
                        center.x + x * half_size,
                        center.y + y * half_size,
                    ));
                }
            }
        }

        Self { vertices }
    }
}

impl Drawable for Cube {
    fn draw(&self, image: &mut Image) {
        let edges = [
            (0, 1), (1, 3), (3, 2), (2, 0), // bottom face
            (4, 5), (5, 7), (7, 6), (6, 4), // top face
            (0, 4), (1, 5), (2, 6), (3, 7)  // vertical edges
        ];

        for &(start, end) in &edges {
            Line::new(&self.vertices[start], &self.vertices[end]).draw(image);
        }
    }
}

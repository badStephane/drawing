// Importation des bibliothèques nécessaires
use raster::{Color, Image};
use rand::Rng;
use std::cmp;

// Trait Drawable avec les méthodes draw et color
pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

// Trait Displayable avec la méthode display
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

// Structure Point avec ses méthodes associées
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // Création d'un nouveau point
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    // Création d'un point avec des coordonnées aléatoires
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            x: rng.gen_range(0..width),
            y: rng.gen_range(0..height),
        }
    }
}

// Implémentation du trait Drawable pour Point
impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color());
    }

    fn color(&self) -> Color {
        Color::rgb(255, 255, 255) // Couleur blanche pour les points
    }
}

// Structure Line avec ses méthodes associées
pub struct Line {
    start: Point,
    end: Point,
}

impl Line {
    // Création d'une nouvelle ligne à partir de deux points
    pub fn new(start: &Point, end: &Point) -> Self {
        Self {
            start: Point::new(start.x, start.y),
            end: Point::new(end.x, end.y),
        }
    }

    // Création d'une ligne avec des points aléatoires
    pub fn random(width: i32, height: i32) -> Self {
        let start = Point::random(width, height);
        let end = Point::random(width, height);
        Self::new(&start, &end)
    }
}

// Implémentation du trait Drawable pour Line
impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        let dx = (self.end.x - self.start.x).abs();
        let dy = (self.end.y - self.start.y).abs();
        let sx = if self.start.x < self.end.x { 1 } else { -1 };
        let sy = if self.start.y < self.end.y { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = self.start.x;
        let mut y = self.start.y;

        // Algorithme de tracé de ligne (Bresenham's line algorithm)
        loop {
            image.display(x, y, self.color());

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

    fn color(&self) -> Color {
        Color::rgb(0, 255, 0) // Couleur verte pour les lignes
    }
}

// Structure Triangle avec ses méthodes associées
pub struct Triangle {
    a: Point,
    b: Point,
    c: Point,
}

impl Triangle {
    // Création d'un nouveau triangle à partir de trois points
    pub fn new(a: &Point, b: &Point, c: &Point) -> Self {
        Self {
            a: Point::new(a.x, a.y),
            b: Point::new(b.x, b.y),
            c: Point::new(c.x, c.y),
        }
    }
}

// Implémentation du trait Drawable pour Triangle
impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        Line::new(&self.a, &self.b).draw(image);
        Line::new(&self.b, &self.c).draw(image);
        Line::new(&self.c, &self.a).draw(image);
    }

    fn color(&self) -> Color {
        Color::rgb(0, 0, 255) // Couleur bleue pour les triangles
    }
}

// Structure Rectangle avec ses méthodes associées
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    // Création d'un nouveau rectangle à partir de deux points
    pub fn new(top_left: &Point, bottom_right: &Point) -> Self {
        Self {
            top_left: Point::new(top_left.x, top_left.y),
            bottom_right: Point::new(bottom_right.x, bottom_right.y),
        }
    }
}

// Implémentation du trait Drawable pour Rectangle
impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let top_right = Point::new(self.bottom_right.x, self.top_left.y);
        let bottom_left = Point::new(self.top_left.x, self.bottom_right.y);

        Line::new(&self.top_left, &top_right).draw(image);
        Line::new(&top_right, &self.bottom_right).draw(image);
        Line::new(&self.bottom_right, &bottom_left).draw(image);
        Line::new(&bottom_left, &self.top_left).draw(image);
    }

    fn color(&self) -> Color {
        Color::rgb(255, 0, 0) // Couleur rouge pour les rectangles
    }
}

// Structure Circle avec ses méthodes associées
pub struct Circle {
    center: Point,
    radius: i32,
}

impl Circle {
    // Création d'un nouveau cercle à partir d'un centre et d'un rayon
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: Point::new(center.x, center.y),
            radius,
        }
    }

    // Création d'un cercle avec un centre et un rayon aléatoires
    pub fn random(width: i32, height: i32) -> Self {
        let center = Point::random(width, height);
        let mut rng = rand::thread_rng();
        let radius = rng.gen_range(1..cmp::min(width, height) / 2);
        Self::new(&center, radius)
    }
}

// Implémentation du trait Drawable pour Circle
impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let mut x = self.radius;
        let mut y = 0;
        let mut err = 0;

        // Algorithme de tracé de cercle (Midpoint circle algorithm)
        while x >= y {
            image.display(self.center.x + x, self.center.y + y, self.color());
            image.display(self.center.x + y, self.center.y + x, self.color());
            image.display(self.center.x - y, self.center.y + x, self.color());
            image.display(self.center.x - x, self.center.y + y, self.color());
            image.display(self.center.x - x, self.center.y - y, self.color());
            image.display(self.center.x - y, self.center.y - x, self.color());
            image.display(self.center.x + y, self.center.y - x, self.color());
            image.display(self.center.x + x, self.center.y - y, self.color());

            y += 1;
            if err <= 0 {
                err += 2 * y + 1;
            }
            if err > 0 {
                x -= 1;
                err -= 2 * x + 1;
            }
        }
    }

    fn color(&self) -> Color {
        Color::rgb(255, 255, 0) // Couleur jaune pour les cercles
    }
}

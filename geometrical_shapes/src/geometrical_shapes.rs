extern crate raster;
extern crate rand;

use raster::{Image, Color};
use rand::Rng;

// Trait Drawable pour dessiner et colorier les formes
pub trait Drawable {
    // Méthode pour dessiner la forme sur une image mutable
    fn draw(&self, image: &mut Image);
    
    // Méthode associée pour générer une couleur aléatoire pour la forme
    fn color() -> Color;
}

// Trait Displayable pour afficher les formes
pub trait Displayable {
    // Méthode pour afficher un pixel coloré à une position spécifiée sur l'image
    fn display(&mut self, x: i32, y: i32, color: Color);
}

// Fonction utilitaire pour générer une couleur aléatoire
fn random_color() -> Color {
    let mut rng = rand::thread_rng();
    Color::rgb(
        rng.gen_range(0..=255),
        rng.gen_range(0..=255),
        rng.gen_range(0..=255)
    )
}

// Structure Point avec ses méthodes associées
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // Constructeur pour créer un nouveau Point avec des coordonnées spécifiées
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    // Méthode pour créer un Point aléatoire dans une zone donnée
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Point {
            x: rng.gen_range(0..width),
            y: rng.gen_range(0..height),
        }
    }
}

// Implémentation du trait Drawable pour Point
impl Drawable for Point {
    // Dessiner le point sur l'image avec une couleur aléatoire
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, Self::color());
    }

    // Générer une couleur aléatoire pour le point
    fn color() -> Color {
        random_color()
    }
}

// Structure Line avec ses méthodes associées
pub struct Line {
    start: Point,
    end: Point,
}

impl Line {
    // Constructeur pour créer une nouvelle ligne à partir de deux points spécifiés
    pub fn new(start: &Point, end: &Point) -> Self {
        Line {
            start: Point { x: start.x, y: start.y },
            end: Point { x: end.x, y: end.y },
        }
    }

    // Méthode pour créer une ligne aléatoire dans une zone donnée
    pub fn random(width: i32, height: i32) -> Self {
        Line {
            start: Point::random(width, height),
            end: Point::random(width, height),
        }
    }
}

// Implémentation du trait Drawable pour Line
impl Drawable for Line {
    // Dessiner la ligne sur l'image avec une couleur aléatoire
    fn draw(&self, image: &mut Image) {
        let dx = (self.end.x - self.start.x).abs();
        let dy = -(self.end.y - self.start.y).abs();
        let sx = if self.start.x < self.end.x { 1 } else { -1 };
        let sy = if self.start.y < self.end.y { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x0 = self.start.x;
        let mut y0 = self.start.y;

        loop {
            image.display(x0, y0, Self::color());
            if x0 == self.end.x && y0 == self.end.y { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }

    // Générer une couleur aléatoire pour la ligne
    fn color() -> Color {
        random_color()
    }
}

// Structure Triangle avec ses méthodes associées
pub struct Triangle {
    p1: Point,
    p2: Point,
    p3: Point,
}

impl Triangle {
    // Constructeur pour créer un nouveau Triangle à partir de trois points spécifiés
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Triangle {
            p1: Point { x: p1.x, y: p1.y },
            p2: Point { x: p2.x, y: p2.y },
            p3: Point { x: p3.x, y: p3.y },
        }
    }
}

impl Drawable for Triangle {
    // Dessiner le triangle sur l'image avec une couleur aléatoire
    fn draw(&self, image: &mut Image) {
        Line::new(&self.p1, &self.p2).draw(image);
        Line::new(&self.p2, &self.p3).draw(image);
        Line::new(&self.p3, &self.p1).draw(image);
    }

    // Générer une couleur aléatoire pour le triangle
    fn color() -> Color {
        random_color()
    }
}

// Structure Rectangle avec ses méthodes associées
pub struct Rectangle {
    p1: Point,
    p2: Point,
}

impl Rectangle {
    // Constructeur pour créer un nouveau Rectangle à partir de deux points spécifiés
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Rectangle {
            p1: Point { x: p1.x, y: p1.y },
            p2: Point { x: p2.x, y: p2.y },
        }
    }
}

impl Drawable for Rectangle {
    // Dessiner le rectangle sur l'image avec une couleur aléatoire
    fn draw(&self, image: &mut Image) {
        // Dessiner les quatre lignes du rectangle
        let p3 = Point::new(self.p1.x, self.p2.y);
        let p4 = Point::new(self.p2.x, self.p1.y);
        Line::new(&self.p1, &p3).draw(image);
        Line::new(&p3, &self.p2).draw(image);
        Line::new(&self.p2, &p4).draw(image);
        Line::new(&p4, &self.p1).draw(image);
    }

    // Générer une couleur aléatoire pour le rectangle
    fn color() -> Color {
        random_color()
    }
}

// Structure Circle avec ses méthodes associées
pub struct Circle {
    center: Point,
    radius: i32,
}

impl Circle {
    // Constructeur pour créer un nouveau Cercle à partir d'un centre et d'un rayon spécifiés
    pub fn new(center: &Point, radius: i32) -> Self {
        Circle {
            center: Point { x: center.x, y: center.y },
            radius,
        }
    }

    // Méthode pour créer un cercle aléatoire dans une zone donnée
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Circle {
            center: Point::random(width, height),
            radius: rng.gen_range(0..width.min(height) / 4),
        }
    }
}

// Dessiner le cercle sur l'image avec une couleur aléatoire
impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let mut x = self.radius;
        let mut y = 0;
        let mut err = 0;

        while x >= y {
            image.display(self.center.x + x, self.center.y + y, Self::color());
            image.display(self.center.x + y, self.center.y + x, Self::color());
            image.display(self.center.x - y, self.center.y + x, Self::color());
            image.display(self.center.x - x, self.center.y + y, Self::color());
            image.display(self.center.x - x, self.center.y - y, Self::color());
            image.display(self.center.x - y, self.center.y - x, Self::color());
            image.display(self.center.x + y, self.center.y - x, Self::color());
            image.display(self.center.x + x, self.center.y - y, Self::color());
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

    fn color() -> Color {
        random_color()
    }
}


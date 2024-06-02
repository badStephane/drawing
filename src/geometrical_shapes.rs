use rand::Rng;
use raster::{Color, Image};

// NB :Ce qui reste a faire implementer les traits//


//Definition de la structure Point
#[derive(Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32
}

//creation d'un nouveau point de maniere aleatoire
impl Point {
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let x: i32 = rand::thread_rng().gen_range(0..max_x);
        let y: i32 = rand::thread_rng().gen_range(0..max_y);
        Self{x, y}
	}

    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x: x,
            y: y
        }
    }
}

//Definition de la structure line
pub struct Line {
    p1: Point, 
    p2: Point
}

//creation d'une nouvelle ligne de maniere aleatoire
impl Line {
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let x: i32 = rand::thread_rng().gen_range(0..max_x);
        let y: i32 = rand::thread_rng().gen_range(0..max_y);
        let x2: i32 = rand::thread_rng().gen_range(0..max_x);
        let y2: i32 = rand::thread_rng().gen_range(0..max_y);
        let p1 = Point{x: x, y: y};
        let p2 = Point{x: x2, y: y2};
        Self::new(&p1, &p2)
    }

    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self {
            p1: p1.clone(), 
            p2: p2.clone()
        }
    }
}
//creation de la structure et de la methode rectangle
pub struct Rectangle {
    p1: Point,
    p2: Point
}

impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self {
            p1: p1.clone(),
            p2: p2.clone()
        }
    }
}

//creation de la structure et de la methode triangle
pub struct Triangle {
    p1: Point,
    p2: Point,
    p3: Point
}

impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self {
            p1: p1.clone(),
            p2: p2.clone(),
            p3: p3.clone()
        }
    }
}

//creation de la structure et de la methode cercle 
pub struct Circle {
    center: Point,
    radius: i32
}

// impl Circle {
//     pub fn random(point: &Point) -> Self {
//         let center = Point::random(point.x, point.y);
//         let accx: i32;
//         let accy: i32;
//         let ray: i32;
//         if point.x - center.x > 500 {
//             accx = center.x;
//         } else {
//             accx = point.x - center.x;
//         }
//         if point.y - center.y > 500 {
//             accy = center.y;
//         } else {
//             accy = point.y - center.y;
//         }
//         if accx < accy {
//             ray = accx;
//         } else {
//             ray = accy;
//         }
//         let radius: i32 = rand::thread_rng().gen_range(0..ray);
//         Self::new(&center, radius)
//     }

//     pub fn new(center: &Point, radius: i32) -> Self {
//         Self {
//             center: center.clone(),
//             radius,
//         }
//     }
// }

impl Circle {
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let x: i32 = rand::thread_rng().gen_range(0..max_x);
        let y: i32 = rand::thread_rng().gen_range(0..max_y);
        let accx: i32;
        let accy: i32;
        let max_r: i32;
        if max_x - x > 500 {
            accx = x;
        } else {
            accx = max_x - x;
        }
        if max_y - y > 500 {
            accy = y;
        } else {
            accy = max_y - y;
        }
        if accx < accy {
            max_r = accx;
        } else {
            max_r = accy;
        }
        let radius: i32 = rand::thread_rng().gen_range(0..max_r);
        let p = Point{x: x, y: y};
        Self::new(&p, radius)
	}

    pub fn new(p: &Point, radius: i32) -> Self {
        Self {
            center: p.clone(),
            radius: radius
        }
    }
}

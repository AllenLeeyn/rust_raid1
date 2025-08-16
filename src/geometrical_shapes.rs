use raster::{Color, Image};
use rand::Rng;
use std::f32::consts::PI;

pub trait Drawable {
    fn draw(&self, img: &mut Image);

    fn color() -> Color {
        let mut rng = rand::rng();
        Color::rgb(
            rng.random_range(0..=255),
            rng.random_range(0..=255),
            rng.random_range(0..=255),
        )
    }
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

#[derive(Clone)]
pub struct Point(pub i32, pub i32);

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Point(x, y)
    } 

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::rng();
        let x = rng.random_range(0..width);
        let y = rng.random_range(0..height);
        Point(x, y)
    }
}

impl Drawable for Point {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        img.display(self.0, self.1, col.clone());
    }
}

pub struct Line(pub Point, pub Point);

impl Line {
    pub fn random(width: i32, height: i32) -> Self {
        Self(Point::random(width, height), Point::random(width, height))
    }

    fn draw_with_color(&self, img: &mut Image, col: Color) {
        let Point(x1, y1) = self.0;
        let Point(x2, y2) = self.1;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let steps = dx.abs().max(dy.abs());

        for i in 0..steps {
            let x = x1 + dx * i / steps;
            let y = y1 + dy * i / steps;
            img.display(x, y, col.clone());
        }
    }
}

impl Drawable for Line {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        let Point(x1, y1) = self.0;
        let Point(x2, y2) = self.1;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let steps = dx.abs().max(dy.abs());

        for i in 0..steps {
            let x = x1 + dx * i / steps;
            let y = y1 + dy * i / steps;
            img.display(x, y, col.clone());
        }
    }
}

pub struct Triangle(pub Point, pub Point, pub Point);

impl Triangle {
    pub fn new(a: &Point, b: &Point, c: &Point) -> Self {
        Self(a.clone(), b.clone(), c.clone())
    }
}

impl Drawable for Triangle {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        Line(self.0.clone(), self.1.clone()).draw_with_color(img, col.clone());
        Line(self.0.clone(), self.2.clone()).draw_with_color(img, col.clone());
        Line(self.1.clone(), self.2.clone()).draw_with_color(img, col.clone());
    }
}

#[derive(Clone)]
pub struct Rectangle(pub Point, pub Point);

impl Rectangle {
    pub fn new(a: &Point, b: &Point) -> Self {
        Self(a.clone(), b.clone())
    }

    pub fn random(width: i32, height: i32) -> Self {
        let p1 = Point::random(width, height);
        let p2 = Point::random(width-p1.0, height-p1.1);
        let p2 = Point(p1.0 + p2.0, p1.1 + p2.1);
        Rectangle(p1, p2)
    }
    
    fn draw_with_color(&self, img: &mut Image, col: Color) {
        let Point(x1, y1) = self.0;
        let Point(x2, y2) = self.1;

        Line(Point::new(x1,y1), Point::new(x2,y1)).draw_with_color(img, col.clone());
        Line(Point::new(x1,y1), Point::new(x1,y2)).draw_with_color(img, col.clone());
        Line(Point::new(x2,y1), Point::new(x2,y2)).draw_with_color(img, col.clone());
        Line(Point::new(x1,y2), Point::new(x2,y2)).draw_with_color(img, col.clone());
    }
}

impl Drawable for Rectangle {
    fn draw(&self, img: &mut Image) {
        let Point(x1, y1) = self.0;
        let Point(x2, y2) = self.1;
        let col = Self::color();

        Line(Point::new(x1,y1), Point::new(x2,y1)).draw_with_color(img, col.clone());
        Line(Point::new(x1,y1), Point::new(x1,y2)).draw_with_color(img, col.clone());
        Line(Point::new(x2,y1), Point::new(x2,y2)).draw_with_color(img, col.clone());
        Line(Point::new(x1,y2), Point::new(x2,y2)).draw_with_color(img, col.clone());
    }
}

pub struct Circle(Point, i32);

impl Circle {
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::rng();
        let r = rng.random_range(0..=255);
        Circle(Point::random(width, height), r)
    }
}

impl Drawable for Circle {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        let Point(cx, cy) = self.0;
        let r = self.1;

        let steps = (2.0 * PI * r as f32) as i32;

        for i in 0..=steps {
            let theta = 2.0 * PI * i as f32 / steps as f32;
            let x = cx as f32 + r as f32 * theta.cos();
            let y = cy as f32 + r as f32 * theta.sin();

            img.display(x.round() as i32, y.round() as i32, col.clone());
        }
    }
}

pub struct Polygon(Point, i32, i32);

impl Polygon {
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::rng();
        let r = rng.random_range(0..=255);
        let sides = rng.random_range(5..=8);
        Polygon(Point::random(width, height), r, sides)
    }
}

impl Drawable for Polygon {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        let Point(cx, cy) = self.0;
        let r = self.1 as f32;
        let sides = self.2 as usize;

        let angle_offset = -PI / 2.0;
        let mut points = Vec::with_capacity(sides);

        for i in 0..sides {
            let theta = 2.0 * PI * i as f32 / sides as f32 + angle_offset;
            let x = cx as f32 + r * theta.cos();
            let y = cy as f32 + r * theta.sin();
            points.push(Point(x.round() as i32, y.round() as i32));
        }

        for i in 0..sides {
            let a = points[i].clone();
            let b = points[(i + 1) % sides].clone(); // wrap around
            Line(a, b).draw_with_color(img, col.clone());
        }
    }
}

pub struct Cube(Rectangle, Rectangle);


impl Cube {
    pub fn new(a: &Rectangle, b: &Rectangle) -> Self {
        Self(a.clone(), b.clone())
    }

    pub fn random(width: i32, height: i32) -> Self {
        Cube(Rectangle::random(width, height), Rectangle::random(width, height))
    }
}

impl Drawable for Cube {
    fn draw(&self, img: &mut Image) {
        let col = Self::color();
        self.0.draw_with_color(img, col.clone());
        self.1.draw_with_color(img, col.clone());

        let Point(x1, y1) = self.0.0;
        let Point(x2, y2) = self.0.1;
        let Point(x3, y3) = self.1.0;
        let Point(x4, y4) = self.1.1;
        Line(Point::new(x1,y1), Point::new(x3,y3)).draw_with_color(img, col.clone());
        Line(Point::new(x2,y2), Point::new(x4,y4)).draw_with_color(img, col.clone());
        Line(Point::new(x1,y2), Point::new(x3,y4)).draw_with_color(img, col.clone());
        Line(Point::new(x2,y1), Point::new(x4,y3)).draw_with_color(img, col.clone());
    }
}

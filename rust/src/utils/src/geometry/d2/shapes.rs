use super::vecs::Vec2;
use crate::hash::{Set, SetBuilder};
use std::fmt::Formatter;

#[derive(Debug)]
pub struct Line {
    start: Vec2,
    end: Vec2,
}

impl Line {
    pub fn new(start: Vec2, end: Vec2) -> Self {
        Self { start, end }
    }

    pub fn points(&self) -> Set<Vec2> {
        let line_direction = (self.end - self.start).sign();
        let mut points: Set<Vec2> = Set::new();

        let mut current_point = self.start;
        points.insert(current_point);

        while current_point != self.end {
            current_point += line_direction;
            points.insert(current_point);
        }

        points
    }
}

#[derive(Copy, Clone)]
pub struct Square {
    top_left: Vec2,
    bottom_right: Vec2,
}

impl Square {
    pub fn new(top_left: impl Into<Vec2>, bottom_right: impl Into<Vec2>) -> Self {
        Self {
            top_left: top_left.into(),
            bottom_right: bottom_right.into(),
        }
    }

    pub fn contains(&self, point: impl Into<Vec2>) -> bool {
        let p = point.into();

        self.top_left.x <= p.x
            && p.x <= self.bottom_right.x
            && self.top_left.y <= p.y
            && p.y <= self.bottom_right.y
    }

    pub fn top_left(&self) -> Vec2 {
        self.top_left
    }

    pub fn top_right(&self) -> Vec2 {
        Vec2::new(self.bottom_right.x, self.top_left.y)
    }

    pub fn bottom_left(&self) -> Vec2 {
        Vec2::new(self.top_left.x, self.bottom_right.y)
    }

    pub fn bottom_right(&self) -> Vec2 {
        self.bottom_right
    }

    pub fn corners(&self) -> impl Iterator<Item = Vec2> {
        vec![
            self.top_left(),
            self.top_right(),
            self.bottom_left(),
            self.bottom_right(),
        ]
        .into_iter()
    }
}

impl std::fmt::Debug for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Square[({:?}), ({:?})]",
            self.top_left, self.bottom_right
        )
    }
}

#[derive(Clone, Copy)]
pub struct Quadrilateral {
    top_left: Vec2,
    top_right: Vec2,
    bottom_left: Vec2,
    bottom_right: Vec2,
}

impl Quadrilateral {
    pub fn new(
        top_left: impl Into<Vec2>,
        top_right: impl Into<Vec2>,
        bottom_left: impl Into<Vec2>,
        bottom_right: impl Into<Vec2>,
    ) -> Self {
        Self {
            top_left: top_left.into(),
            top_right: top_right.into(),
            bottom_left: bottom_left.into(),
            bottom_right: bottom_right.into(),
        }
    }

    pub fn top_left(&self) -> Vec2 {
        self.top_left
    }

    pub fn top_right(&self) -> Vec2 {
        self.top_right
    }

    pub fn bottom_left(&self) -> Vec2 {
        self.bottom_left
    }

    pub fn bottom_right(&self) -> Vec2 {
        self.bottom_right
    }

    pub fn corners(&self) -> impl Iterator<Item = Vec2> {
        vec![
            self.top_left(),
            self.top_right(),
            self.bottom_left(),
            self.bottom_right(),
        ]
        .into_iter()
    }
}

impl std::fmt::Debug for Quadrilateral {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Quad[({:?}), ({:?}), ({:?}), ({:?})]",
            self.top_left, self.top_right, self.bottom_left, self.bottom_right
        )
    }
}

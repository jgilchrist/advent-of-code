use crate::geometry::d2::coordinates::{CardinalDirection, PrincipalWinds};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
}

impl Vec2 {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn move_in_direction(&self, dir: impl Into<Self>) -> Self {
        self.move_in_direction_by(dir, 1)
    }

    #[must_use]
    pub fn move_in_direction_by(&self, dir: impl Into<Self>, amount: u32) -> Self {
        *self + dir.into() * amount as i32
    }

    pub fn cardinal_direction_to(&self, other: &Self) -> Option<CardinalDirection> {
        (*other - *self).try_into().ok()
    }

    pub fn chessboard_distance_from(&self, rhs: impl Into<Self>) -> usize {
        let r = rhs.into();
        let x_dist = (self.x - r.x).abs();
        let y_dist = (self.y - r.y).abs();
        x_dist.max(y_dist).try_into().unwrap()
    }

    pub fn manhattan_distance_from(&self, rhs: impl Into<Self>) -> usize {
        let r = rhs.into();

        ((self.x - r.x).abs() + (self.y - r.y).abs())
            .try_into()
            .unwrap()
    }

    #[must_use]
    pub fn sign(&self) -> Self {
        Self {
            x: self.x.signum(),
            y: self.y.signum(),
        }
    }

    pub fn neighbours4(self) -> impl Iterator<Item = Self> {
        CardinalDirection::ALL
            .map(move |dir| self.move_in_direction(dir))
            .into_iter()
    }

    pub fn neighbours8(self) -> impl Iterator<Item = Self> {
        PrincipalWinds::ALL
            .map(move |dir| self.move_in_direction(dir))
            .into_iter()
    }
}

impl<T: Into<Self>> Add<T> for Vec2 {
    type Output = Self;

    fn add(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();

        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Into<Self>> AddAssign<T> for Vec2 {
    fn add_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
    }
}

impl<T: Into<Self>> Sub<T> for Vec2 {
    type Output = Self;

    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Into<Self>> SubAssign<T> for Vec2 {
    fn sub_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
    }
}

impl Mul<i32> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<i32> for Vec2 {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Neg for Vec2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl From<(i32, i32)> for Vec2 {
    fn from(val: (i32, i32)) -> Self {
        Self::new(val.0, val.1)
    }
}

impl From<(u32, u32)> for Vec2 {
    fn from(val: (u32, u32)) -> Self {
        Self::new(val.0 as i32, val.1 as i32)
    }
}

impl From<(usize, usize)> for Vec2 {
    fn from(val: (usize, usize)) -> Self {
        Self::new(val.0 as i32, val.1 as i32)
    }
}

impl std::fmt::Debug for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl std::fmt::Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

use core::fmt::Debug;
use std::any::Any;

pub trait Value {
    fn as_any(&self) -> &dyn Any;
}
impl Value for i32 {
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Value for f32 {
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Value for bool {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub trait Litteral {
    fn value(&self) -> Box<dyn Value>;
}

pub struct Stack {
    s: Vec<Box<dyn Litteral>>,
}

impl Stack {
    pub fn new() -> Stack {
        Stack { s: vec![] }
    }

    pub fn push(&mut self, val: Box<dyn Litteral>) {
        self.s.push(val);
    }

    pub fn pop(&mut self) -> Option<Box<dyn Litteral>> {
        self.s.pop()
    }
}

#[derive(Debug, Clone)]
pub struct Integer {
    identifier: String,
    pub value: i32,
    size: usize,
}

#[derive(Debug, Clone)]
pub struct Float {
    identifier: String,
    value: f32,
    size: usize,
}

#[derive(Debug, Clone)]
pub struct Bool {
    identifier: String,
    value: bool,
    size: usize,
}

impl Integer {
    pub fn new(identifier: &str, value: i32) -> Integer {
        Integer {
            identifier: String::from(identifier),
            value,
            size: 32,
        }
    }

    pub fn unbox(&self) -> i32 {
        let val = &self.value();
        *val.as_any().downcast_ref::<i32>().unwrap()
    }
}

impl Float {
    pub fn new(identifier: &str, value: f32) -> Float {
        Float {
            identifier: String::from(identifier),
            value,
            size: 32,
        }
    }
}

impl Bool {
    pub fn new(identifier: &str, value: bool) -> Bool {
        Bool {
            identifier: String::from(identifier),
            value,
            size: 1,
        }
    }
}

impl Litteral for Integer {
    fn value(&self) -> Box<dyn Value> {
        Box::new(self.value)
    }
}

impl Litteral for Float {
    fn value(&self) -> Box<dyn Value> {
        Box::new(self.value)
    }
}

impl Litteral for Bool {
    fn value(&self) -> Box<dyn Value> {
        Box::new(self.value)
    }
}

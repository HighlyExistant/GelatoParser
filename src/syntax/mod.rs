mod operators;
use std::{cell::UnsafeCell, fmt::{Debug, Display}, rc::Rc};

pub use operators::*;

pub trait AbstractOperation {
    fn precedence(&self) -> usize;
}

#[derive(Debug, Clone)]
pub enum Operation<V, U: AbstractOperation, B: AbstractOperation> {
    Value(V),
    Unary {
        ty: U,
        val: OperationNode<V, U, B>,
    },
    Binary {
        ty: B,
        lhs: OperationNode<V, U, B>,
        rhs: OperationNode<V, U, B>,
    },
}

impl<V: Display, U: AbstractOperation, B: AbstractOperation> Display for Operation<V, U, B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut indent = String::new();
        Self::print_helper(Some(self), &mut indent, false, f)
    }
}

impl<V, U: AbstractOperation, B: AbstractOperation> Operation<V, U, B> {
    fn print_helper(root: Option<&Operation<V, U, B>>, indent: &mut String, last: bool, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
        where V: Display {
        if let Some(root) = root {
            f.write_str(format!("{}", indent).as_str())?;
            if last {
                f.write_str("R----")?;
                indent.push_str("   ");
            } else {
                f.write_str("L----")?;
                indent.push_str("|  ");
            }
            let node = root;

            let mut str1 = indent.clone();
            let mut str2 = indent.clone();
            match node {
                Operation::Binary { ty, lhs, rhs } => {
                    Self::print_helper(Some(lhs.value()), &mut str1, false, f)?;
                    Self::print_helper(Some(rhs.value()), &mut str2, true, f)?;
                }
                Operation::Unary { ty, val } => {

                }
                Operation::Value(value) => {
                    let value = format!("{}", value);
                    f.write_str(format!("{}\n", value).as_str())?;
                }
            }
        }
        Ok(())
    }
}

impl<V, U: AbstractOperation, B: AbstractOperation> AbstractOperation for Operation<V, U, B> {
    fn precedence(&self) -> usize {
        match self {
            Self::Binary { ty, lhs, rhs } => {
                ty.precedence()
            }
            Self::Unary { ty, val } => {
                ty.precedence()
            }
            Self::Value(_) => {
                0
            }
        }
    }
}

#[derive(Clone)]
pub struct OperationNode<V, U: AbstractOperation, B: AbstractOperation> {
    value: Rc<UnsafeCell<Operation<V, U, B>>>,
}
impl<V: Debug, U: AbstractOperation + Debug, B: AbstractOperation + Debug> Debug for OperationNode<V, U, B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{:#?}", self.value()))
    }
}
impl<V, U: AbstractOperation, B: AbstractOperation> AbstractOperation for OperationNode<V, U, B> {
    fn precedence(&self) -> usize {
        self.value().precedence()
    }
}

impl<V, U: AbstractOperation, B: AbstractOperation> OperationNode<V, U, B> {
    pub fn new(op: Operation<V, U, B>) -> Self {
        Self { value: Rc::new(UnsafeCell::new(op)) }
    }
    pub fn value(&self) -> &mut Operation<V, U, B> {
        unsafe { self.value.get().as_mut().unwrap() }
    }
    pub fn is_leaf(&self) -> bool {
        if let Operation::Value(op) = self.value() {
            true
        } else {
            false
        }
    }
    pub fn is_unary(&self) -> bool {
        if let Operation::Unary { ty, val } = self.value() {
            true
        } else {
            false
        }
    }
    pub fn is_binary(&self) -> bool {
        if let Operation::Binary { ty, lhs, rhs } = self.value() {
            true
        } else {
            false
        }
    }
    pub fn right(&self) -> Option<&OperationNode<V, U, B>> {
        match self.value() {
            Operation::Binary { ty, lhs, rhs } => {
                Some(rhs)
            }
            Operation::Unary { ty, val } => {
                Some(val)
            }
            _ => None
        }
    }
    pub fn left(&self) -> Option<&OperationNode<V, U, B>> {
        match self.value() {
            Operation::Binary { ty, lhs, rhs } => {
                Some(lhs)
            }
            Operation::Unary { ty, val } => {
                Some(val)
            }
            _ => None
        }
    }
    
    pub fn right_mut(&self) -> Option<&mut OperationNode<V, U, B>> {
        match self.value() {
            Operation::Binary { ty, lhs, rhs } => {
                Some(rhs)
            }
            Operation::Unary { ty, val } => {
                Some(val)
            }
            _ => None
        }
    }
    pub fn left_mut(&self) -> Option<&mut OperationNode<V, U, B>> {
        match self.value() {
            Operation::Binary { ty, lhs, rhs } => {
                Some(lhs)
            }
            Operation::Unary { ty, val } => {
                Some(val)
            }
            _ => None
        }
    }
    pub fn set(&self, op: Self)
        where Self: Clone {
        match self.value() {
            Operation::Unary { ty, val } => {
                *val = op.clone();
            }
            _ => {}
        }
    }
    pub fn rotate_left(&mut self) 
        where Self: Clone, V: Clone, U: Clone, B: Clone {
        let root = self.value.clone(); // save value
        match self.value().clone() {
            Operation::Binary { ty, lhs, rhs } => {
                if !rhs.is_binary() {
                    return; // Nothing to be done
                }
                let t1 = rhs.left().unwrap().clone();
                self.value = rhs.value.clone();
                self.left_mut().unwrap().value = root.clone();
                self.left_mut().unwrap().right_mut().unwrap().value = t1.value.clone();
            }
            Operation::Unary { ty, val } => {
                if !val.is_binary() {
                    return; // Nothing to be done
                }
                let lhs = val.left().unwrap().clone();
                self.set(lhs.clone());
                self.value = val.value.clone(); // make root
                self.left_mut().unwrap().value = root; // make prev root = left child

            }
            _ => {}
        }
    }
    pub fn rotate_right(&mut self) 
        where Self: Clone, V: Clone, U: Clone, B: Clone {
        let root = self.value.clone(); // save value
        match self.value().clone() {
            Operation::Binary { ty, lhs, rhs } => {
                if !lhs.is_binary() {
                    return; // Nothing to be done
                }
                let t1 = lhs.right().unwrap().clone();
                self.value = lhs.value.clone();
                self.right_mut().unwrap().value = root.clone();
                self.right_mut().unwrap().left_mut().unwrap().value = t1.value.clone();
            }
            Operation::Unary { ty, val } => {
                if !val.is_binary() {
                    return; // Nothing to be done
                }
                let rhs = val.right().unwrap().clone();
                self.set(rhs.clone());
                self.value = val.value.clone(); // make root
                self.left_mut().unwrap().value = root; // make prev root = left child
            }
            _ => {}
        }
    }
    // returns whether it bubbled
    pub fn bubble(&mut self) 
        where Self: Clone, V: Clone, U: Clone, B: Clone {
        self.bubble_left();
        let right = if let Some(r) = self.right() {
            r
        } else {
            return;
        };
        let precedence = self.precedence();
        self.right_mut().unwrap().bubble();

        
        if precedence < right.precedence() {
            self.rotate_left();
        }
    }
    pub fn bubble_left(&mut self) 
        where Self: Clone, V: Clone, U: Clone, B: Clone {
        let left = if let Some(r) = self.left() {
            r
        } else {
            return;
        };
        let precedence = self.precedence();
        self.left_mut().unwrap().bubble_left();
        
        if precedence < left.precedence() {
            self.rotate_right();
        }
    }
    /// Clones value recursively, not via cloning the reference
    /// in O(N) time.
    pub fn recreate(&self) -> Self 
        where B: Clone, U: Clone, V: Clone {
        match self.value() {
            Operation::Binary { ty, lhs, rhs } => {
                Self::new(Operation::Binary { 
                    ty: ty.clone(), 
                    lhs: lhs.recreate(), 
                    rhs: rhs.recreate() 
                })
            }
            Operation::Unary { ty, val } => {
                Self::new(Operation::Unary { 
                    ty: ty.clone(), 
                    val: val.recreate()
                })
            }
            Operation::Value(value) => {
                Self::new(Operation::Value(value.clone()))
            }
        }
    }
}
impl<V: Display, U: AbstractOperation, B: AbstractOperation> Display for OperationNode<V, U, B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.value().fmt(f)
    }
}

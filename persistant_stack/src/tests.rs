use super::*;

#[test]
fn new_stack_is_empty() {
    let stack: Stack<i32> = Stack::new();

    assert!(stack.is_empty());
    assert_eq!(stack.peek(), None);
}

#[test]
fn push_adds_element_to_top() {
    let stack = Stack::new().push(10).push(20);

    assert_eq!(stack.peek(), Some(&20));
    assert!(!stack.is_empty());
}

#[test]
fn pop_returns_top_element() {
    let stack = Stack::new().push(10).push(20);

    let (value, remaining) = stack.pop().unwrap();

    assert_eq!(value, 20);
    assert_eq!(remaining.peek(), Some(&10));
}

#[test]
fn pop_on_empty_stack_returns_none() {
    let stack: Stack<i32> = Stack::new();

    assert!(stack.pop().is_none());
}

#[test]
fn previous_versions_remain_unchanged() {
    let first = Stack::new().push(10);
    let second = first.push(20);
    let third = second.push(30);

    assert_eq!(first.peek(), Some(&10));
    assert_eq!(second.peek(), Some(&20));
    assert_eq!(third.peek(), Some(&30));
}

#[test]
fn pop_does_not_modify_original_stack() {
    let original = Stack::new().push(10).push(20);

    let (value, remaining) = original.pop().unwrap();

    assert_eq!(value, 20);
    assert_eq!(remaining.peek(), Some(&10));
    assert_eq!(original.peek(), Some(&20));
}

#[test]
fn multiple_pops_reach_empty_stack() {
    let stack = Stack::new().push(1).push(2).push(3);

    let (v1, stack) = stack.pop().unwrap();
    let (v2, stack) = stack.pop().unwrap();
    let (v3, stack) = stack.pop().unwrap();

    assert_eq!((v1, v2, v3), (3, 2, 1));
    assert!(stack.is_empty());
}

#[test]
fn cloned_stack_versions_are_independent() {
    let first = Stack::new().push(10).push(20);
    let second = first.clone();

    let (value, remaining) = second.pop().unwrap();

    assert_eq!(value, 20);
    assert_eq!(remaining.peek(), Some(&10));
    assert_eq!(first.peek(), Some(&20));
}

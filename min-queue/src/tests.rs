use super::MinQueue;
#[test]
fn new_queue_is_empty() {
    let queue = MinQueue::<i32>::new();

    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.front(), None);
    assert_eq!(queue.min(), None);
}

#[test]
fn default_creates_empty_queue() {
    let queue = MinQueue::<i32>::default();

    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.min(), None);
}

#[test]
fn empty_queue_pop_returns_none() {
    let mut queue = MinQueue::<i32>::new();

    assert_eq!(queue.pop(), None);
    assert!(queue.is_empty());
}

#[test]
fn empty_queue_front_and_min_return_none() {
    let queue = MinQueue::<i32>::new();

    assert_eq!(queue.front(), None);
    assert_eq!(queue.min(), None);
}

#[test]
fn push_increases_length() {
    let mut queue = MinQueue::new();

    queue.push(10);
    assert_eq!(queue.len(), 1);

    queue.push(20);
    assert_eq!(queue.len(), 2);

    queue.push(30);
    assert_eq!(queue.len(), 3);

    assert!(!queue.is_empty());
}

#[test]
fn pop_decreases_length() {
    let mut queue = MinQueue::new();

    queue.push(10);
    queue.push(20);
    queue.push(30);

    assert_eq!(queue.pop(), Some(10));
    assert_eq!(queue.len(), 2);

    assert_eq!(queue.pop(), Some(20));
    assert_eq!(queue.len(), 1);

    assert_eq!(queue.pop(), Some(30));
    assert_eq!(queue.len(), 0);

    assert!(queue.is_empty());
}

#[test]
fn pop_preserves_fifo_order() {
    let mut queue = MinQueue::new();

    queue.push(10);
    queue.push(20);
    queue.push(30);
    queue.push(40);

    assert_eq!(queue.pop(), Some(10));
    assert_eq!(queue.pop(), Some(20));
    assert_eq!(queue.pop(), Some(30));
    assert_eq!(queue.pop(), Some(40));
    assert_eq!(queue.pop(), None);
}

#[test]
fn front_does_not_remove_element() {
    let mut queue = MinQueue::new();

    queue.push(10);
    queue.push(20);

    assert_eq!(queue.front(), Some(&10));
    assert_eq!(queue.front(), Some(&10));
    assert_eq!(queue.len(), 2);
}

#[test]
fn front_changes_after_pop() {
    let mut queue = MinQueue::new();

    queue.push(10);
    queue.push(20);
    queue.push(30);

    assert_eq!(queue.front(), Some(&10));

    queue.pop();

    assert_eq!(queue.front(), Some(&20));
}

// --------------------------------------------------
// Minimum tracking
// --------------------------------------------------

#[test]
fn min_returns_only_element() {
    let mut queue = MinQueue::new();

    queue.push(42);

    assert_eq!(queue.min(), Some(&42));
}

#[test]
fn min_returns_smallest_element() {
    let mut queue = MinQueue::new();

    queue.push(5);
    queue.push(3);
    queue.push(7);
    queue.push(2);
    queue.push(8);

    assert_eq!(queue.min(), Some(&2));
}

#[test]
fn min_updates_when_smaller_value_is_pushed() {
    let mut queue = MinQueue::new();

    queue.push(10);
    assert_eq!(queue.min(), Some(&10));

    queue.push(5);
    assert_eq!(queue.min(), Some(&5));

    queue.push(2);
    assert_eq!(queue.min(), Some(&2));
}

#[test]
fn min_remains_when_larger_value_is_pushed() {
    let mut queue = MinQueue::new();

    queue.push(2);
    queue.push(5);
    queue.push(10);
    queue.push(20);

    assert_eq!(queue.min(), Some(&2));
}

#[test]
fn min_updates_after_minimum_is_popped() {
    let mut queue = MinQueue::new();

    queue.push(1);
    queue.push(3);
    queue.push(2);

    assert_eq!(queue.min(), Some(&1));

    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.min(), Some(&2));
}

#[test]
fn min_updates_after_all_smaller_values_are_popped() {
    let mut queue = MinQueue::new();

    queue.push(1);
    queue.push(2);
    queue.push(3);

    assert_eq!(queue.min(), Some(&1));

    queue.pop();
    assert_eq!(queue.min(), Some(&2));

    queue.pop();
    assert_eq!(queue.min(), Some(&3));

    queue.pop();
    assert_eq!(queue.min(), None);
}

#[test]
fn minimum_can_be_in_the_middle_of_the_queue() {
    let mut queue = MinQueue::new();

    queue.push(10);
    queue.push(2);
    queue.push(8);

    assert_eq!(queue.front(), Some(&10));
    assert_eq!(queue.min(), Some(&2));

    queue.pop();

    assert_eq!(queue.front(), Some(&2));
    assert_eq!(queue.min(), Some(&2));
}

// --------------------------------------------------
// Duplicate values
// --------------------------------------------------

#[test]
fn duplicate_minimums_are_handled_correctly() {
    let mut queue = MinQueue::new();

    queue.push(2);
    queue.push(1);
    queue.push(1);
    queue.push(3);

    assert_eq!(queue.min(), Some(&1));

    assert_eq!(queue.pop(), Some(2));
    assert_eq!(queue.min(), Some(&1));

    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.min(), Some(&1));

    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.min(), Some(&3));
}

#[test]
fn all_elements_can_be_equal() {
    let mut queue = MinQueue::new();

    for _ in 0..10 {
        queue.push(7);
    }

    assert_eq!(queue.len(), 10);
    assert_eq!(queue.min(), Some(&7));

    for _ in 0..10 {
        assert_eq!(queue.pop(), Some(7));
    }

    assert!(queue.is_empty());
    assert_eq!(queue.min(), None);
}

#[test]
fn duplicate_values_preserve_fifo_order() {
    let mut queue = MinQueue::new();

    queue.push(3);
    queue.push(1);
    queue.push(3);
    queue.push(1);
    queue.push(3);

    assert_eq!(queue.pop(), Some(3));
    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), Some(3));
    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), Some(3));
}

// --------------------------------------------------
// Ordered and special integer inputs
// --------------------------------------------------

#[test]
fn increasing_values() {
    let mut queue = MinQueue::new();

    for value in 1..=100 {
        queue.push(value);
        assert_eq!(queue.min(), Some(&1));
    }

    for expected in 1..=100 {
        assert_eq!(queue.pop(), Some(expected));
    }
}

#[test]
fn decreasing_values() {
    let mut queue = MinQueue::new();

    for value in (1..=100).rev() {
        queue.push(value);
        assert_eq!(queue.min(), Some(&value));
    }

    for expected in (1..=100).rev() {
        assert_eq!(queue.pop(), Some(expected));
    }
}

#[test]
fn negative_values() {
    let mut queue = MinQueue::new();

    queue.push(-5);
    queue.push(-10);
    queue.push(0);
    queue.push(-20);
    queue.push(5);

    assert_eq!(queue.min(), Some(&-20));

    queue.pop();
    queue.pop();

    assert_eq!(queue.min(), Some(&-20));
}

#[test]
fn handles_integer_boundaries() {
    let mut queue = MinQueue::new();

    queue.push(i32::MAX);
    queue.push(0);
    queue.push(i32::MIN);

    assert_eq!(queue.min(), Some(&i32::MIN));

    assert_eq!(queue.pop(), Some(i32::MAX));
    assert_eq!(queue.pop(), Some(0));
    assert_eq!(queue.min(), Some(&i32::MIN));
}

// --------------------------------------------------
// Alternating push/pop and internal queue transfers
// --------------------------------------------------

#[test]
fn push_after_queue_becomes_empty() {
    let mut queue = MinQueue::new();

    queue.push(5);
    queue.push(3);

    assert_eq!(queue.pop(), Some(5));
    assert_eq!(queue.pop(), Some(3));
    assert!(queue.is_empty());

    queue.push(8);
    queue.push(2);

    assert_eq!(queue.front(), Some(&8));
    assert_eq!(queue.min(), Some(&2));
    assert_eq!(queue.pop(), Some(8));
    assert_eq!(queue.min(), Some(&2));
    assert_eq!(queue.pop(), Some(2));
    assert_eq!(queue.min(), None);
}

#[test]
fn push_after_pop_preserves_fifo_order() {
    let mut queue = MinQueue::new();

    queue.push(1);
    queue.push(2);
    queue.push(3);

    assert_eq!(queue.pop(), Some(1));

    queue.push(4);
    queue.push(5);

    assert_eq!(queue.pop(), Some(2));
    assert_eq!(queue.pop(), Some(3));
    assert_eq!(queue.pop(), Some(4));
    assert_eq!(queue.pop(), Some(5));
}

#[test]
fn minimum_survives_mixed_operations() {
    let mut queue = MinQueue::new();

    queue.push(8);
    queue.push(4);
    queue.push(6);

    assert_eq!(queue.min(), Some(&4));

    queue.pop();
    assert_eq!(queue.min(), Some(&4));

    queue.push(2);
    assert_eq!(queue.min(), Some(&2));

    queue.pop();
    assert_eq!(queue.min(), Some(&2));

    queue.pop();
    assert_eq!(queue.min(), Some(&2));

    queue.pop();
    assert_eq!(queue.min(), None);
}

// --------------------------------------------------
// Clear
// --------------------------------------------------

#[test]
fn clear_removes_all_elements() {
    let mut queue = MinQueue::new();

    queue.push(5);
    queue.push(2);
    queue.push(8);

    queue.clear();

    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.front(), None);
    assert_eq!(queue.min(), None);
    assert_eq!(queue.pop(), None);
}

#[test]
fn queue_can_be_reused_after_clear() {
    let mut queue = MinQueue::new();

    queue.push(1);
    queue.push(2);
    queue.clear();

    queue.push(10);
    queue.push(5);

    assert_eq!(queue.len(), 2);
    assert_eq!(queue.front(), Some(&10));
    assert_eq!(queue.min(), Some(&5));
}

// --------------------------------------------------
// Generic types
// --------------------------------------------------

#[test]
fn works_with_strings() {
    let mut queue = MinQueue::new();

    queue.push(String::from("pear"));
    queue.push(String::from("apple"));
    queue.push(String::from("orange"));

    assert_eq!(queue.front().map(String::as_str), Some("pear"));
    assert_eq!(queue.min().map(String::as_str), Some("apple"));

    assert_eq!(queue.pop().as_deref(), Some("pear"));
    assert_eq!(queue.min().map(String::as_str), Some("apple"));
}

#[test]
fn works_with_characters() {
    let mut queue = MinQueue::new();

    queue.push('z');
    queue.push('b');
    queue.push('m');
    queue.push('a');

    assert_eq!(queue.min(), Some(&'a'));

    assert_eq!(queue.pop(), Some('z'));
    assert_eq!(queue.min(), Some(&'a'));
}
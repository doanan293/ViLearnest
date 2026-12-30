//! The order of chapters in a course and of lessons in a chapter.

use std::collections::{HashMap, HashSet};

use crate::error::AppError;

/// The place of one chapter or lesson.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderItem {
    /// The chapter or lesson.
    pub id: String,
    /// Its place, from 1.
    pub position: i32,
}

/// Checks a new order. `siblings` are all items of the course or chapter with their current places;
/// the ones that `items` leaves out keep theirs.
///
/// # Errors
///
/// `INVALID_ORDER` when an item is unknown or named twice, or when a place is below 1 or taken.
pub fn validate_order(items: &[OrderItem], siblings: &[OrderItem]) -> Result<(), AppError> {
    let wanted: HashMap<&str, i32> = items
        .iter()
        .map(|item| (item.id.as_str(), item.position))
        .collect();
    if items.is_empty() || wanted.len() != items.len() {
        return Err(invalid_order("Name every item once, and at least one"));
    }
    if items.iter().any(|item| item.position < 1) {
        return Err(invalid_order("Positions start at 1"));
    }
    let known = siblings
        .iter()
        .filter(|sibling| wanted.contains_key(sibling.id.as_str()));
    if known.count() != items.len() {
        return Err(invalid_order("Every item must belong to the same parent"));
    }
    let mut taken = HashSet::new();
    let is_unique = siblings.iter().all(|sibling| {
        let position = wanted.get(sibling.id.as_str());
        taken.insert(*position.unwrap_or(&sibling.position))
    });
    if is_unique {
        Ok(())
    } else {
        Err(invalid_order("Two items cannot have the same position"))
    }
}

fn invalid_order(detail: &str) -> AppError {
    AppError::invalid_input("INVALID_ORDER", detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(items: &[(&str, i32)]) -> Vec<OrderItem> {
        let items = items.iter().map(|&(id, position)| OrderItem {
            id: id.to_owned(),
            position,
        });
        items.collect()
    }

    #[test]
    fn items_can_swap_or_move_to_a_free_place() {
        let siblings = order(&[("a", 1), ("b", 2), ("c", 3)]);
        for items in [
            order(&[("a", 2), ("b", 1)]),
            order(&[("c", 9)]),
            order(&[("a", 1)]),
        ] {
            assert!(validate_order(&items, &siblings).is_ok(), "{items:?}");
        }
    }

    #[test]
    fn a_broken_order_is_refused() {
        let siblings = order(&[("a", 1), ("b", 2)]);
        for items in [
            order(&[]),
            order(&[("a", 1), ("a", 2)]),
            order(&[("a", 0)]),
            order(&[("a", -1)]),
            order(&[("a", 2)]),
            order(&[("a", 3), ("b", 3)]),
            order(&[("a", 1), ("elsewhere", 5)]),
        ] {
            let error = validate_order(&items, &siblings).unwrap_err();
            assert_eq!(error.code, "INVALID_ORDER", "{items:?}");
        }
    }
}

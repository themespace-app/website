//! Where things are on the board, in pegs.
use std::collections::BTreeMap;

/// Pieces beside each other in a group, before it starts another row.
const MOST: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    /// Touching counts, so there's always a peg between two.
    fn hits(self, other: Self) -> bool {
        self.x < other.x + other.w + 1
            && other.x < self.x + self.w + 1
            && self.y < other.y + other.h + 1
            && other.y < self.y + self.h + 1
    }
}

/// How many pieces a group of `apps` has beside each other.
pub fn across(apps: usize, columns: i32) -> i32 {
    let most = ((columns - 1) / 5).clamp(1, MOST);
    let rows = (apps as i32 + most - 1) / most;
    (apps as i32 + rows - 1) / rows.max(1)
}

/// The width and height of something with this many apps. The first row of pegs is
/// for the group's name.
pub fn size(apps: usize, columns: i32) -> (i32, i32) {
    let across = across(apps, columns).max(1);
    let rows = (apps as i32 + across - 1) / across;
    (across * 5 + 1, rows * 6 + 1)
}

/// Something on the board: the ID of a group, or an app's program.
pub type Places = BTreeMap<String, [i32; 2]>;

/// What's on the board and how many apps are in it.
pub type Items = Vec<(String, usize)>;

/// In reading order.
fn order(items: &Items, places: &Places) -> Items {
    let mut items = items.clone();
    items.sort_by_key(|(id, _)| places.get(id).map_or([i32::MAX; 2], |[x, y]| [*y, *x]));
    items
}

/// Where each is drawn: inside the board, with none over another. `first` stays
/// where it is, and what's under it moves down. What has no place gets a free one.
pub fn settle(
    items: &Items,
    places: &Places,
    first: Option<&str>,
    columns: i32,
) -> BTreeMap<String, Area> {
    let mut done: BTreeMap<String, Area> = BTreeMap::new();
    let mut items = order(items, places);
    items.sort_by_key(|(id, _)| Some(&**id) != first);
    for (id, apps) in items {
        let (w, h) = size(apps, columns);
        let free = |area: &Area| !done.values().any(|other| area.hits(*other));
        let last = (columns - w).max(0);
        let area = match places.get(&id) {
            Some([x, y]) => {
                let x = (*x).clamp(0, last);
                (*y.max(&0)..).map(|y| Area { x, y, w, h }).find(free)
            }
            None => (0..)
                .flat_map(|y| (0..=last).map(move |x| Area { x, y, w, h }))
                .find(free),
        };
        done.insert(id, area.expect("the board goes on downward"));
    }
    done
}

/// Everything in rows, in the order it's in now.
pub fn rows(items: &Items, places: &Places, columns: i32) -> BTreeMap<String, Area> {
    let mut done = BTreeMap::new();
    let (mut x, mut y, mut tall) = (0, 0, 0);
    for (id, apps) in order(items, places) {
        let (w, h) = size(apps, columns);
        if x > 0 && x + w > columns {
            (x, y, tall) = (0, y + tall + 1, 0);
        }
        done.insert(id, Area { x, y, w, h });
        x += w + 1;
        tall = tall.max(h);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(list: &[(&str, usize)]) -> Items {
        list.iter().map(|(id, n)| ((*id).to_owned(), *n)).collect()
    }

    fn apart(areas: &BTreeMap<String, Area>) {
        for (a, one) in areas {
            for (b, two) in areas {
                assert!(a == b || !one.hits(*two), "{a} {one:?} and {b} {two:?}");
            }
        }
    }

    #[test]
    fn the_dropped_one_stays_and_the_rest_move_down() {
        let items = items(&[("a", 1), ("b", 3), ("c", 1)]);
        let places = Places::from([
            ("a".to_owned(), [2, 1]),
            ("b".to_owned(), [3, 2]),
            ("c".to_owned(), [3, 9]),
        ]);
        let areas = settle(&items, &places, Some("b"), 46);
        assert_eq!((areas["b"].x, areas["b"].y), (3, 2));
        assert_eq!(areas["a"].x, 2);
        assert!(areas["a"].y > 2);
        apart(&areas);
    }

    #[test]
    fn a_new_one_takes_the_first_free_place() {
        let items = items(&[("a", 1), ("new", 1)]);
        let places = Places::from([("a".to_owned(), [0, 0])]);
        let areas = settle(&items, &places, None, 46);
        assert_eq!((areas["new"].x, areas["new"].y), (7, 0));
    }

    #[test]
    fn everything_fits_any_width() {
        let items = items(&[("a", 1), ("b", 14), ("c", 4), ("d", 2)]);
        let places = Places::from([("b".to_owned(), [40, 3]), ("c".to_owned(), [-4, -2])]);
        for columns in [6, 13, 20, 46, 90] {
            for areas in [
                settle(&items, &places, None, columns),
                rows(&items, &places, columns),
            ] {
                assert_eq!(areas.len(), 4);
                apart(&areas);
                for area in areas.values() {
                    assert!(area.x >= 0 && area.y >= 0 && area.x + area.w <= columns);
                }
            }
        }
    }
}

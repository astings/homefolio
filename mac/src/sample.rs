use plist::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Tile {
    Empty,
    Icon(String),
    Widget,
    Covered,
    Unknown,
}

pub const DOCK: usize = 48;

pub struct Sample(pub [Tile; DOCK + 4]);

impl Sample {
    pub fn load() -> Self {
        let fixture =
            Value::from_reader_xml(&include_bytes!("../../tests/fixtures/phone.plist")[..])
                .expect("bundled phone fixture");
        let lists = fixture.as_dictionary().unwrap()["iconState"]
            .as_array()
            .unwrap();
        let mut slots = std::array::from_fn(|_| Tile::Empty);
        // shortcut: positions are staged for this one fixture until S03 owns grid layout.
        for (page, positions) in
            lists
                .iter()
                .zip([&[DOCK, DOCK + 1][..], &[0, 2, 1], &[24, 32, 33]])
        {
            for (item, &slot) in page.as_array().unwrap().iter().zip(positions) {
                let item = item.as_dictionary().unwrap();
                slots[slot] = if item.contains_key("gridSize") {
                    Tile::Widget
                } else if let Some(name) = item.get("displayName").and_then(Value::as_string) {
                    Tile::Icon(name.into())
                } else {
                    Tile::Unknown
                };
            }
        }
        for slot in [3, 6, 7, 25, 26, 27, 28, 29, 30, 31] {
            slots[slot] = Tile::Covered;
        }
        // Extra invented icons make the drag and loading trial denser.
        for (slot, name) in [
            (4, "Camera"),
            (5, "Music"),
            (8, "Journal"),
            (9, "Weather"),
            (10, "Pulse"),
            (11, "Clock"),
            (12, "Photos"),
            (13, "Podcasts"),
            (34, "Mail"),
            (35, "Notes"),
            (36, "Studio"),
            (37, "Compass"),
            (38, "Books"),
            (39, "Files"),
            (40, "Messages"),
            (41, "Focus"),
        ] {
            slots[slot] = Tile::Icon(name.into());
        }
        Self(slots)
    }

    pub fn move_icon(&mut self, from: usize, to: usize) -> bool {
        if from == to
            || !matches!(self.0[from], Tile::Icon(_))
            || !matches!(self.0[to], Tile::Empty | Tile::Icon(_))
        {
            return false;
        }
        self.0.swap(from, to);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_preserves_the_other_placement_and_protected_items() {
        let mut sample = Sample::load();
        let maps = Tile::Icon("Maps".into());
        assert_eq!(sample.0[1], maps);
        assert_eq!(sample.0[DOCK + 1], maps);
        assert_eq!(sample.0[24], Tile::Widget);
        assert_eq!(sample.0[33], Tile::Unknown);
        for target in [24, 25, 33] {
            assert!(!sample.move_icon(1, target));
        }
        assert!(sample.move_icon(1, 47));
        assert_eq!(sample.0[47], maps);
        assert_eq!(sample.0[1], Tile::Empty);
        assert_eq!(sample.0[DOCK + 1], maps);
        assert!(!sample.move_icon(1, 47));
    }

    #[test]
    fn swapping_twice_restores_the_fixture() {
        let mut sample = Sample::load();
        let original = sample.0.clone();
        assert!(sample.move_icon(0, 32));
        assert_eq!(sample.0[32], Tile::Icon("Travel".into()));
        assert!(sample.move_icon(32, 0));
        assert_eq!(sample.0, original);
    }
}

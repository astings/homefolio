//! Cell arithmetic for one grid of `columns` x `rows`. Cells are numbered in reading order.

use crate::{Cell, PlacementId};

pub(crate) type Placed = [(PlacementId, Cell)];

pub(crate) fn overlaps(a: &Cell, b: &Cell) -> bool {
    a.row < b.row + b.height
        && b.row < a.row + a.height
        && a.column < b.column + b.width
        && b.column < a.column + a.width
}

/// Inside the grid and clear of every placed footprint.
pub(crate) fn free(columns: usize, rows: usize, placed: &Placed, cell: &Cell) -> bool {
    cell.column + cell.width <= columns
        && cell.row + cell.height <= rows
        && !placed.iter().any(|(_, other)| overlaps(other, cell))
}

pub(crate) fn at(columns: usize, start: usize, (width, height): (usize, usize)) -> Cell {
    Cell {
        row: start / columns,
        column: start % columns,
        width,
        height,
    }
}

/// The first free footprint of `size` whose top-left cell is at or after cell number `from`.
pub(crate) fn first_fit(
    columns: usize,
    rows: usize,
    placed: &Placed,
    from: usize,
    size: (usize, usize),
) -> Option<Cell> {
    (from..columns * rows)
        .map(|start| at(columns, start, size))
        .find(|cell| free(columns, rows, placed, cell))
}

/// The free single cell nearest `to` by |Δrow| + |Δcolumn|, ties broken in reading order.
pub(crate) fn nearest(columns: usize, rows: usize, placed: &Placed, to: &Cell) -> Option<Cell> {
    (0..columns * rows)
        .map(|start| at(columns, start, (1, 1)))
        .filter(|cell| free(columns, rows, placed, cell))
        .min_by_key(|cell| cell.row.abs_diff(to.row) + cell.column.abs_diff(to.column))
}

/// First-fit in list order. Stops at the first size that does not fit, so a short result
/// means overflow.
pub(crate) fn pack(
    columns: usize,
    rows: usize,
    sizes: impl IntoIterator<Item = (usize, usize)>,
) -> Vec<Cell> {
    let mut placed = Vec::new();
    for size in sizes {
        let Some(cell) = first_fit(columns, rows, &placed, 0, size) else {
            break;
        };
        placed.push((PlacementId::GAP, cell));
    }
    placed.into_iter().map(|(_, cell)| cell).collect()
}

/// The one list whose first-fit packing, each gap as one cell, reproduces `placed`: each item
/// at its top-left cell, a gap for each free cell, nothing for covered cells. `placed` must not
/// overlap.
pub(crate) fn pad(columns: usize, rows: usize, placed: &Placed) -> Vec<PlacementId> {
    (0..columns * rows)
        .map(|start| at(columns, start, (1, 1)))
        .filter_map(
            |unit| match placed.iter().find(|(_, c)| overlaps(c, &unit)) {
                None => Some(PlacementId::GAP),
                Some((id, c)) => (c.row == unit.row && c.column == unit.column).then_some(*id),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packing_a_padded_list_reproduces_the_arrangement() {
        let cell = |row, column, width, height| Cell {
            row,
            column,
            width,
            height,
        };
        let placed: Vec<_> = [
            cell(3, 0, 4, 2),
            cell(0, 2, 2, 2),
            cell(1, 1, 1, 1),
            cell(5, 3, 1, 1),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, cell)| (PlacementId(index), cell))
        .collect();
        let list = pad(4, 6, &placed);
        assert_eq!(list.len(), 24 - 8 - 4 - 1 - 1 + 4);
        let size = |id: &PlacementId| match id.is_gap() {
            true => (1, 1),
            false => (placed[id.0].1.width, placed[id.0].1.height),
        };
        let packed = pack(4, 6, list.iter().map(size));
        assert_eq!(packed.len(), list.len());
        let mut again: Vec<_> = list
            .into_iter()
            .zip(packed)
            .filter(|(id, _)| !id.is_gap())
            .collect();
        again.sort_by_key(|(id, _)| *id);
        assert_eq!(again, placed);
    }
}

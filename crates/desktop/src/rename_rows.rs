//! Soft wrapping for filenames. All indices refer to the unchanged UTF-8 buffer.
use super::*;

pub(super) struct RenameRows {
    line: WrappedLine,
    starts: Vec<usize>,
    height: Pixels,
    first: usize,
    visible: usize,
}

impl RenameRows {
    pub(super) fn shape(input: &Input, width: f32, w: &Window, cx: &App) -> Option<Self> {
        let t = input.theme.read(cx);
        let font_size = input.font_size(cx);
        let height = px((font_size * 1.5).ceil());
        let text: SharedString = input.buffer.text.clone().into();
        if text.is_empty() {
            return None;
        }
        let runs = input.text_runs(text.len(), crate::ui_style::font(t), rgb(t.text).into());
        let available = px((width - 2. * INLINE_NAME_INSET - 4.).max(1.));
        let line = w
            .text_system()
            .shape_text(text, px(font_size), &runs, Some(available), None)
            .ok()?
            .into_iter()
            .next()?;
        let mut starts = vec![0];
        for boundary in line.wrap_boundaries() {
            let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
            starts.push(glyph.index);
        }
        let max_rows = ((w.viewport_size().height - px(40.)) / height)
            .floor()
            .max(1.) as usize;
        let visible = starts.len().min(max_rows);
        let caret_row = starts.partition_point(|&start| start <= input.caret_index()) - 1;
        let first = input
            .wrapped
            .as_ref()
            .map_or(0, |rows| rows.first)
            .min(caret_row)
            .max((caret_row + 1).saturating_sub(visible))
            .min(starts.len() - visible);
        Some(Self {
            line,
            starts,
            height,
            first,
            visible,
        })
    }

    pub(super) fn text_height(&self) -> Pixels {
        self.height * self.visible
    }

    fn position(&self, index: usize) -> Point<Pixels> {
        let row = self.starts.partition_point(|&start| start <= index) - 1;
        let line = &self.line.unwrapped_layout;
        point(
            line.x_for_index(index) - line.x_for_index(self.starts[row]),
            self.height * row - self.height * self.first,
        )
    }

    pub(super) fn index(&self, p: Point<Pixels>) -> usize {
        let y = (p.y + self.height * self.first)
            .clamp(px(0.), self.height * self.starts.len() - px(1.));
        self.line
            .closest_index_for_position(point(p.x, y), self.height)
            .unwrap_or_else(|i| i)
    }

    pub(super) fn vertical(&self, index: usize, down: bool) -> usize {
        let p = self.position(index);
        self.index(point(
            p.x,
            p.y + self.height * if down { 1.5 } else { -0.5 },
        ))
    }

    pub(super) fn range_bounds(
        &self,
        bounds: Bounds<Pixels>,
        range: Range<usize>,
    ) -> Bounds<Pixels> {
        let start = self.position(range.start);
        let end = self.position(range.end);
        let width = if end.y == start.y {
            (end.x - start.x).max(px(1.))
        } else {
            px(1.)
        };
        Bounds::new(bounds.origin + start, size(width, self.height))
    }

    pub(super) fn paint(
        &self,
        bounds: Bounds<Pixels>,
        selected: Range<usize>,
        color: u32,
        w: &mut Window,
        cx: &mut App,
    ) {
        let ink = rgb(color);
        let line = &self.line.unwrapped_layout;
        for row in self.first..self.first + self.visible {
            let start = self.starts[row];
            let end = self.starts.get(row + 1).copied().unwrap_or(self.line.len());
            let from = selected.start.max(start);
            let to = selected.end.min(end);
            if from < to {
                let origin = bounds.origin
                    + point(
                        line.x_for_index(from) - line.x_for_index(start),
                        self.height * (row - self.first),
                    );
                w.paint_quad(fill(
                    Bounds::new(
                        origin,
                        size(line.x_for_index(to) - line.x_for_index(from), self.height),
                    ),
                    ink,
                ));
            }
        }
        let origin = bounds.origin - point(px(0.), self.height * self.first);
        self.line
            .paint(origin, self.height, TextAlign::Left, None, w, cx)
            .ok();
    }
}

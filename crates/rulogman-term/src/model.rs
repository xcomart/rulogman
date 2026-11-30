//! The terminal model: an ANSI parser plus a scrollback aware screen buffer.
//!
//! [`TerminalModel`] wraps `alacritty_terminal`'s [`Term`] and drives it with
//! bytes that arrive from an SSH channel. It deliberately does **not** spawn a
//! local PTY - `alacritty_terminal::tty` is unused - and it is not `Send`,
//! because it is only ever touched from the UI thread.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::{Dimensions, GridCell, Scroll};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::ClipboardType;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config, TermMode};
use alacritty_terminal::vte::ansi::{CursorShape, Processor, Rgb as VteRgb};

use crate::charset::{Charset, CharsetDecoder};
use crate::cwd::CwdTracker;
use crate::keys::TermModes;
use crate::lines::{LineKeeper, LinePredicate};
use crate::snapshot::{
    CursorPos, RunFlags, ScrollPosition, StyledRun, TerminalLine, TerminalSnapshot,
};
use crate::theme::{Rgb, TerminalTheme};

/// Grid geometry handed to [`Term::new`] and [`Term::resize`].
#[derive(Debug, Clone, Copy)]
struct TermDimensions {
    columns: usize,
    screen_lines: usize,
    total_lines: usize,
}

impl TermDimensions {
    fn new(cols: u16, rows: u16, scrollback: usize) -> Self {
        let columns = cols as usize;
        let screen_lines = rows as usize;
        Self {
            columns,
            screen_lines,
            total_lines: screen_lines.saturating_add(scrollback),
        }
    }
}

impl Dimensions for TermDimensions {
    fn total_lines(&self) -> usize {
        self.total_lines
    }

    fn screen_lines(&self) -> usize {
        self.screen_lines
    }

    fn columns(&self) -> usize {
        self.columns
    }
}

/// State the [`EventListener`] shares with the model.
#[derive(Debug, Default)]
struct SharedState {
    /// Title change requested since the last drain.
    ///
    /// The outer `Option` means "a change happened", the inner one carries the
    /// new title (`None` after `OSC 2` with an empty argument / `ResetTitle`).
    pending_title: Option<Option<String>>,
    /// Replies the terminal wants to send back over the channel, for example
    /// the answer to a Device Status Report.
    pty_output: Vec<u8>,
    /// Color queries — `OSC 4;n;?`, `OSC 10;?` to `OSC 12;?` — the chunk being
    /// parsed asked, each with the place in [`Self::pty_output`] its answer
    /// belongs.
    ///
    /// The answer needs the palette, and the palette is the scheme plus what
    /// the program redefined, which lives in the `Term` the parser holds while
    /// the questions arrive. So they are answered once the chunk is parsed,
    /// each spliced in where it was asked: a program that follows `OSC 11;?`
    /// with a Device Attributes query, to learn whether the first one is
    /// supported at all, reads the answers in the order it asked.
    color_requests: Vec<ColorRequest>,
    /// Whether a `BEL` arrived since the last drain.
    ///
    /// A flag rather than a count: every bell the shell rings between two
    /// drains asks for the same one thing — the user's attention — and ringing
    /// it twice is not twice as urgent. A `find` that fails a hundred times in
    /// a row is exactly the case that makes a counter useless.
    bell: bool,
    /// The last clipboard write the remote asked for with `OSC 52` since the
    /// last drain; only the last one matters, as on any clipboard.
    clipboard: Option<ClipboardWrite>,
}

/// A clipboard write a remote program asked for with `OSC 52` — how tmux and
/// vim inside an SSH session put a copy on *this* computer's clipboard.
///
/// Only writes: alacritty's default policy refuses the read, which would let
/// any program on the far end read whatever the user last copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardWrite {
    /// `true` for the primary selection (`OSC 52;p` or `;s`), `false` for the
    /// clipboard (`;c`).
    pub selection: bool,
    /// The text to put there, already decoded from the sequence's base64.
    pub text: String,
}

/// A color query waiting for the palette; see [`SharedState::color_requests`].
struct ColorRequest {
    /// Offset in [`SharedState::pty_output`] the answer goes to.
    at: usize,
    /// The palette slot asked about, numbered as [`TerminalTheme::slot`]
    /// numbers them.
    index: usize,
    /// Writes the answer, in the form and with the terminator the question
    /// came in.
    format: Arc<dyn Fn(VteRgb) -> String + Send + Sync>,
}

impl std::fmt::Debug for ColorRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorRequest")
            .field("at", &self.at)
            .field("index", &self.index)
            .finish_non_exhaustive()
    }
}

/// Event sink that funnels the few events we care about into [`SharedState`].
#[derive(Debug, Clone)]
struct EventProxy {
    state: Rc<RefCell<SharedState>>,
}

impl EventListener for EventProxy {
    fn send_event(&self, event: Event) {
        match event {
            Event::Title(title) => self.state.borrow_mut().pending_title = Some(Some(title)),
            Event::ResetTitle => self.state.borrow_mut().pending_title = Some(None),
            Event::Bell => self.state.borrow_mut().bell = true,
            Event::ClipboardStore(target, text) => {
                self.state.borrow_mut().clipboard = Some(ClipboardWrite {
                    selection: matches!(target, ClipboardType::Selection),
                    text,
                });
            }
            Event::PtyWrite(text) => {
                self.state
                    .borrow_mut()
                    .pty_output
                    .extend_from_slice(text.as_bytes());
            }
            Event::ColorRequest(index, format) => {
                let mut state = self.state.borrow_mut();
                let at = state.pty_output.len();
                state
                    .color_requests
                    .push(ColorRequest { at, index, format });
            }
            _ => {}
        }
    }
}

/// A terminal screen fed by a byte stream.
pub struct TerminalModel {
    term: Term<EventProxy>,
    parser: Processor,
    state: Rc<RefCell<SharedState>>,
    theme: TerminalTheme,
    scrollback: usize,
    title: Option<String>,
    /// Watches the same bytes for working directory announcements, which the
    /// `alacritty` parser discards.
    cwd: CwdTracker,
    /// What the incoming bytes mean, and what outgoing ones have to be.
    ///
    /// Kept here rather than at the transport because it is the emulator's
    /// question: the model is the only thing that sees the whole byte stream,
    /// and the input encoder needs the same answer the decoder is using.
    charset: Charset,
    /// Inbound decoder, `None` exactly when the charset is UTF-8.
    ///
    /// The absence is the fast path and not merely an optimization: `vte` decodes
    /// UTF-8 itself, including partial sequences across chunks, so a UTF-8
    /// session must reach it as the untouched bytes it always did.
    decoder: Option<CharsetDecoder>,
    /// Reused destination for the decoder, so a decoded session does not
    /// allocate a `String` for every chunk that arrives.
    decode_buf: String,
    /// The stream's lines, kept so the screen can be redrawn from them under a
    /// line filter; `None` — every shell — unless [`Self::keep_lines`] asked.
    lines: Option<LineKeeper>,
    /// Reused destination for what the line keeper lets through.
    lines_buf: Vec<u8>,
}

/// Lines kept beyond the scrollback depth, for the rows of the screen itself:
/// as many as the tallest grid a pane can be.
const KEPT_SCREEN_LINES: usize = 1000;

impl std::fmt::Debug for TerminalModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (cols, rows) = self.size();
        f.debug_struct("TerminalModel")
            .field("cols", &cols)
            .field("rows", &rows)
            .field("scrollback", &self.scrollback)
            .field("title", &self.title)
            .field("cwd", &self.cwd.cwd())
            .field("charset", &self.charset)
            .finish_non_exhaustive()
    }
}

impl TerminalModel {
    /// Create a terminal of `cols` x `rows` cells with `scrollback` lines of
    /// history.
    ///
    /// Both dimensions are clamped to at least one cell.
    pub fn new(cols: u16, rows: u16, scrollback: usize, theme: TerminalTheme) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);

        let state = Rc::new(RefCell::new(SharedState::default()));
        let term = Self::build_term(cols, rows, scrollback, Rc::clone(&state));

        Self {
            term,
            parser: Processor::new(),
            state,
            theme,
            scrollback,
            title: None,
            cwd: CwdTracker::new(),
            charset: Charset::default(),
            decoder: None,
            decode_buf: String::new(),
            lines: None,
            lines_buf: Vec::new(),
        }
    }

    /// Keeps the stream's lines from now on, as many as the scrollback and the
    /// screen can show, so that [`Self::set_line_filter`] can redraw from them.
    ///
    /// For a followed file: a shell's output is not lines but a screen drawn by
    /// cursor movement, and keeping it would cost memory for nothing a filter
    /// could use.
    pub fn keep_lines(&mut self) {
        if self.lines.is_none() {
            self.lines = Some(LineKeeper::new(self.scrollback + KEPT_SCREEN_LINES));
        }
    }

    /// Shows only the lines `predicate` accepts — judged on their visible text,
    /// without escape sequences or the line ending — or every line with `None`.
    ///
    /// The screen and the scrollback are drawn again from the kept lines, so
    /// the change applies to what is already there as much as to what comes.
    /// While a filter is in force, a line is shown only once it has ended.
    /// Returns `false`, changing nothing, unless [`Self::keep_lines`] was
    /// called.
    pub fn set_line_filter(&mut self, predicate: Option<LinePredicate>) -> bool {
        let Some(mut keeper) = self.lines.take() else {
            return false;
        };
        let (cols, rows) = self.size();
        self.term = Self::build_term(cols, rows, self.scrollback, Rc::clone(&self.state));
        self.parser = Processor::new();
        let mut out = std::mem::take(&mut self.lines_buf);
        out.clear();
        keeper.replay_with(predicate, &mut out);
        self.lines = Some(keeper);
        self.advance(&out);
        self.lines_buf = out;
        true
    }

    /// Whether a line filter is in force.
    pub fn is_line_filtered(&self) -> bool {
        self.lines.as_ref().is_some_and(LineKeeper::is_filtering)
    }

    fn build_term(
        cols: u16,
        rows: u16,
        scrollback: usize,
        state: Rc<RefCell<SharedState>>,
    ) -> Term<EventProxy> {
        let config = Config {
            scrolling_history: scrollback,
            ..Config::default()
        };
        let dimensions = TermDimensions::new(cols, rows, scrollback);
        Term::new(config, &dimensions, EventProxy { state })
    }

    /// Feed raw bytes coming from the remote shell into the parser.
    ///
    /// Returns `true` when the bytes announced a new working directory, so a
    /// caller can react to a directory change without polling
    /// [`TerminalModel::cwd`] on every chunk.
    ///
    /// On a session whose charset is not UTF-8 the chunk is transcoded first,
    /// and the emulator sees the UTF-8 it is the only thing able to read. That
    /// costs the escape sequences nothing: every supported charset is
    /// ASCII-transparent, so `ESC`, `CSI` and the OSC terminators come out of
    /// the decoder as the same bytes that went in.
    pub fn feed(&mut self, bytes: &[u8]) -> bool {
        if self.decoder.is_some() {
            // Taken apart and put back to satisfy the borrow checker: the
            // decoder and the buffer are both fields of `self`, and `advance`
            // wants `self` too.
            let mut buf = std::mem::take(&mut self.decode_buf);
            buf.clear();
            if let Some(decoder) = &mut self.decoder {
                decoder.decode(bytes, &mut buf);
            }
            let cwd_changed = self.deliver(buf.as_bytes());
            self.decode_buf = buf;
            return cwd_changed;
        }

        self.deliver(bytes)
    }

    /// Hands decoded bytes to the emulator — through the line keeper, when
    /// lines are being kept.
    fn deliver(&mut self, bytes: &[u8]) -> bool {
        let Some(keeper) = &mut self.lines else {
            return self.advance(bytes);
        };
        let mut out = std::mem::take(&mut self.lines_buf);
        out.clear();
        keeper.feed(bytes, &mut out);
        let cwd_changed = self.advance(&out);
        self.lines_buf = out;
        cwd_changed
    }

    /// Feed text rulogman generated itself, bypassing the charset decoder.
    ///
    /// The distinction matters: a notice such as a failed port forwarding is
    /// written *here*, in UTF-8, and is not part of the remote host's byte
    /// stream. Running it through an EUC-KR decoder would mangle every non-ASCII
    /// character in it — and worse, hand the decoder bytes that split its
    /// pending state, corrupting the next real chunk from the host.
    pub fn feed_str(&mut self, text: &str) -> bool {
        self.advance(text.as_bytes())
    }

    /// Drive the emulator and the directory watcher with UTF-8 bytes.
    fn advance(&mut self, bytes: &[u8]) -> bool {
        // Runs before the emulator because the sequences it looks for are the
        // ones `alacritty` drops; it only observes and never rewrites `bytes`.
        // It runs after the charset decoder for a different reason: the `OSC 7`
        // payload is text too, and a path from a legacy-charset shell would
        // otherwise arrive as bytes the tracker rejects as non-UTF-8.
        let cwd_changed = self.cwd.feed(bytes).is_some();

        self.parser.advance(&mut self.term, bytes);
        self.answer_color_requests();

        if let Some(title) = self.state.borrow_mut().pending_title.take() {
            self.title = title;
        }

        cwd_changed
    }

    /// Answers the color queries the last chunk asked, each at the place among
    /// the replies where it was asked; see [`SharedState::color_requests`].
    ///
    /// A query sees the palette as the whole chunk left it — the same thing
    /// `alacritty` itself answers with, since it resolves them later still.
    fn answer_color_requests(&self) {
        let mut state = self.state.borrow_mut();
        if state.color_requests.is_empty() {
            return;
        }
        let requests = std::mem::take(&mut state.color_requests);
        // Back to front, so splicing one answer in leaves the offsets of the
        // ones before it where they were.
        for request in requests.into_iter().rev() {
            let color = self.theme.slot(request.index, Some(self.term.colors()));
            let answer = (request.format)(VteRgb {
                r: color.r,
                g: color.g,
                b: color.b,
            });
            state
                .pty_output
                .splice(request.at..request.at, answer.into_bytes());
        }
    }

    /// Resize the terminal, clamping both dimensions to at least one cell.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if self.size() == (cols, rows) {
            return;
        }
        self.term
            .resize(TermDimensions::new(cols, rows, self.scrollback));
    }

    /// Current size as `(cols, rows)`.
    pub fn size(&self) -> (u16, u16) {
        let grid = self.term.grid();
        (grid.columns() as u16, grid.screen_lines() as u16)
    }

    /// Where the viewport currently sits in the scrollback.
    ///
    /// The cheap half of [`TerminalModel::snapshot`], for callers that want the
    /// scroll position every frame and the screen contents not at all.
    pub fn scroll_position(&self) -> ScrollPosition {
        let grid = self.term.grid();
        ScrollPosition {
            display_offset: grid.display_offset(),
            history: grid.history_size(),
            rows: grid.screen_lines(),
        }
    }

    /// Build an immutable view of the visible screen for the renderer.
    pub fn snapshot(&self) -> TerminalSnapshot {
        let grid = self.term.grid();
        let cols = grid.columns();
        let rows = grid.screen_lines();
        let display_offset = grid.display_offset();

        let mut lines = Vec::with_capacity(rows);
        for row in 0..rows {
            let line = Line(row as i32 - display_offset as i32);
            lines.push(self.build_line(&grid[line], cols));
        }

        let content = self.term.renderable_content();
        let cursor_point = content.cursor.point;
        let cursor_row = cursor_point.line.0 as isize + display_offset as isize;
        let cursor_in_view = cursor_row >= 0 && (cursor_row as usize) < rows;
        let cursor = CursorPos {
            line: cursor_row.clamp(0, rows.saturating_sub(1) as isize) as u16,
            col: cursor_point.column.0.min(cols.saturating_sub(1)) as u16,
        };
        let cursor_visible = cursor_in_view && content.cursor.shape != CursorShape::Hidden;

        TerminalSnapshot {
            cols: cols as u16,
            rows: rows as u16,
            lines,
            cursor,
            cursor_visible,
            display_offset,
            total_scrollback: grid.history_size(),
        }
    }

    /// Build the rows of an absolute range of the scrollback.
    ///
    /// Rows are addressed the way a selection is: `0` is the oldest line the
    /// history still holds and `history + rows - 1` is the bottom of the live
    /// screen, so the numbering does not shift when the viewport scrolls. That
    /// is what lets a selection made across a scroll be copied afterwards —
    /// [`TerminalModel::snapshot`] only ever carries the rows on screen.
    ///
    /// The range is clamped to the rows that exist, so a caller holding a
    /// selection older than the scrollback still gets back what is left of
    /// it rather than a panic.
    pub fn lines(&self, rows: Range<usize>) -> Vec<TerminalLine> {
        let grid = self.term.grid();
        let cols = grid.columns();
        let history = grid.history_size();
        let total = history + grid.screen_lines();
        let start = rows.start.min(total);
        let end = rows.end.min(total);
        (start..end)
            .map(|row| self.build_line(&grid[Line(row as i32 - history as i32)], cols))
            .collect()
    }

    /// Turn a single grid row into style runs.
    fn build_line(&self, row: &alacritty_terminal::grid::Row<Cell>, cols: usize) -> TerminalLine {
        // Drop trailing cells that render as blank default background so that
        // an untouched row produces no runs at all.
        let mut len = cols;
        while len > 0 && row[Column(len - 1)].is_empty() {
            len -= 1;
        }

        let mut runs: Vec<StyledRun> = Vec::new();
        let mut current: Option<StyledRun> = None;

        for col in 0..len {
            let cell = &row[Column(col)];

            // The trailing half of a double width character carries no glyph of
            // its own; skipping it keeps the column alignment intact because the
            // wide character already occupies two cells when rendered.
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }

            let (fg, bg, flags) = self.cell_style(cell);
            // Only plain ASCII cells may share a run: their glyphs advance by
            // exactly one cell in a monospace font, so shaping them together
            // still lands every character on its own column. Everything else
            // becomes a run of its own, because a fallback font's advance would
            // otherwise drag the rest of the run off the grid.
            let simple = cell.c.is_ascii() && cell.zerowidth().is_none();
            let extends = simple
                && current.as_ref().is_some_and(|run| {
                    run.text.is_ascii() && run.fg == fg && run.bg == bg && run.flags == flags
                });

            if extends {
                let run = current.as_mut().expect("checked above");
                push_cell(&mut run.text, cell);
                run.cells += 1;
            } else {
                if let Some(run) = current.take() {
                    runs.push(run);
                }
                let mut text = String::new();
                push_cell(&mut text, cell);
                current = Some(StyledRun {
                    text,
                    start_col: col as u16,
                    cells: if cell.flags.contains(Flags::WIDE_CHAR) {
                        2
                    } else {
                        1
                    },
                    fg,
                    bg,
                    flags,
                });
            }
        }

        if let Some(run) = current {
            runs.push(run);
        }

        // The last cell of a row carries `WRAPLINE` when the line was folded
        // onto the next row rather than ended there. Such a cell never counts
        // as blank, so the trailing trim above can never have dropped it, and
        // reading the raw column is the same check alacritty makes when it
        // extracts a selection of its own.
        let wrapped = cols > 0 && row[Column(cols - 1)].flags.contains(Flags::WRAPLINE);

        TerminalLine { runs, wrapped }
    }

    /// Resolve the final colors and attributes of a single cell.
    fn cell_style(&self, cell: &Cell) -> (Rgb, Rgb, RunFlags) {
        let flags = run_flags(cell.flags);
        let overrides = Some(self.term.colors());
        let mut fg = self.theme.resolve_over(cell.fg, true, flags, overrides);
        let mut bg = self.theme.resolve_over(cell.bg, false, flags, overrides);

        if flags.contains(RunFlags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if flags.contains(RunFlags::HIDDEN) {
            fg = bg;
        }

        (fg, bg, flags)
    }

    /// Scroll the viewport; positive values move up into the scrollback.
    pub fn scroll_lines(&mut self, delta: i32) {
        self.term.scroll_display(Scroll::Delta(delta));
    }

    /// Jump back to the bottom of the scrollback.
    pub fn scroll_to_bottom(&mut self) {
        self.term.scroll_display(Scroll::Bottom);
    }

    /// Forget the scrollback, keeping the live screen.
    ///
    /// The rows that have already scrolled off the screen go; the ones the user
    /// is looking at — prompt, cursor and all — stay exactly where they are.
    /// That is the difference from [`TerminalModel::reset`], which throws the
    /// screen away too: this is a housekeeping command aimed at the history, not
    /// a fresh start, so the title and the working directory are left alone as
    /// well. Neither describes the output, and the remote shell has no way of
    /// knowing it should announce them again.
    ///
    /// The viewport lands back at the bottom, because whatever offset it held
    /// counted from a history that no longer exists.
    pub fn clear_scrollback(&mut self) {
        self.term.grid_mut().clear_history();
        // What a filter redraws has to stop where the screen now starts. The
        // screen's rows are at most that many lines; a line folded over two
        // rows keeps one older line than the screen shows, which the next
        // redraw brings back — a small price next to losing a visible one.
        let rows = self.term.grid().screen_lines();
        if let Some(keeper) = &mut self.lines {
            keeper.keep_last(rows);
        }
    }

    /// Replace the color scheme. Existing content is re-colored on the next
    /// [`TerminalModel::snapshot`].
    ///
    /// What a program redefined for itself stays laid over the new scheme, as
    /// it does in `xterm`, until the program resets it (`OSC 104`,
    /// `OSC 110`–`112`) or the terminal is [reset](TerminalModel::reset). This
    /// runs on every settings change, and a font size changed in the settings
    /// is no reason to take a program's colors away from it.
    pub fn set_theme(&mut self, theme: TerminalTheme) {
        self.theme = theme;
    }

    /// The color scheme as configured.
    pub fn theme(&self) -> &TerminalTheme {
        &self.theme
    }

    /// The palette the screen is drawn with: the scheme, with whatever the
    /// program running in the terminal redefined through `OSC 4` and
    /// `OSC 10`–`12` laid over it.
    ///
    /// What the pane paints its own background, cursor and preedit with, so a
    /// program that turns the background white gets a white pane rather than
    /// white cells on the scheme's black.
    pub fn palette(&self) -> TerminalTheme {
        self.theme.overlaid(self.term.colors())
    }

    /// Set the charset the byte stream is in, in both directions.
    ///
    /// Called once per connection, before any byte arrives — and again on a
    /// reconnect, where dropping the old decoder is exactly right: the partial
    /// multi-byte sequence it was holding belonged to a stream that no longer
    /// exists, and completing it with the first bytes of the new one would
    /// produce a character neither host sent.
    ///
    /// Only the transcoding changes. The emulator is never told, because every
    /// supported charset is ASCII-transparent and therefore leaves the control
    /// bytes it parses exactly where they were.
    pub fn set_charset(&mut self, charset: Charset) {
        self.charset = charset;
        self.decoder = (!charset.is_utf8()).then(|| CharsetDecoder::new(charset));
    }

    /// The charset in use, which input encoders need as well.
    pub fn charset(&self) -> Charset {
        self.charset
    }

    /// Window title set through `OSC 0` / `OSC 2`, if any.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Working directory of the remote shell, as announced through `OSC 7` or
    /// `OSC 1337`.
    ///
    /// `None` until a shell reports one; shells that never emit either sequence
    /// leave this empty for the whole session.
    pub fn cwd(&self) -> Option<&str> {
        self.cwd.cwd()
    }

    /// How many directory announcements the shell has made so far, the same
    /// directory again included — a count that goes up each time a shell
    /// configured to announce draws its prompt. See [`CwdTracker::reports`].
    pub fn cwd_reports(&self) -> u64 {
        self.cwd.reports()
    }

    /// Whether [`TerminalModel::cwd`] was reported by a shell on the same host
    /// as the first report, rather than by one nested inside it over `ssh`.
    ///
    /// See [`CwdTracker::on_first_host`]; `true` when there is nothing to
    /// compare.
    pub fn cwd_on_first_host(&self) -> bool {
        self.cwd.on_first_host()
    }

    /// Terminal modes relevant for key encoding.
    pub fn modes(&self) -> TermModes {
        let mode = self.term.mode();
        TermModes {
            app_cursor: mode.contains(TermMode::APP_CURSOR),
            app_keypad: mode.contains(TermMode::APP_KEYPAD),
            bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
            mouse_report_click: mode.contains(TermMode::MOUSE_REPORT_CLICK),
            mouse_drag: mode.contains(TermMode::MOUSE_DRAG),
            mouse_motion: mode.contains(TermMode::MOUSE_MOTION),
            sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
        }
    }

    /// Take the bytes the terminal wants to send back to the remote side.
    ///
    /// Escape sequences such as a Device Status Report (`CSI 6 n`) expect an
    /// answer on the same channel; the caller is responsible for writing the
    /// returned bytes to the SSH channel. Returns an empty vector when there is
    /// nothing to send.
    pub fn take_pty_output(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.state.borrow_mut().pty_output)
    }

    /// Take the pending bell, clearing it.
    ///
    /// `true` exactly once per run of bells: the caller turns it into whatever
    /// the platform's idea of "look over here" is, and a bell that has already
    /// been announced must not be announced again on the next chunk of output.
    pub fn take_bell(&mut self) -> bool {
        std::mem::take(&mut self.state.borrow_mut().bell)
    }

    /// Take the clipboard write the remote last asked for, clearing it.
    pub fn take_clipboard_write(&mut self) -> Option<ClipboardWrite> {
        self.state.borrow_mut().clipboard.take()
    }

    /// Reset the terminal to its initial state, dropping screen, scrollback,
    /// title, working directory, the colors a program redefined and any
    /// half-parsed escape sequence.
    ///
    /// The charset itself survives — it describes the host, not the screen — but
    /// the decoder's pending bytes go the same way the parser's do, and for the
    /// same reason.
    pub fn reset(&mut self) {
        let (cols, rows) = self.size();
        self.term = Self::build_term(cols, rows, self.scrollback, Rc::clone(&self.state));
        self.parser = Processor::new();
        self.title = None;
        self.cwd.reset();
        self.set_charset(self.charset);
        *self.state.borrow_mut() = SharedState::default();
        // The kept lines were the old stream's; the filter stays, since it is
        // the reader's and not the stream's.
        if let Some(keeper) = &mut self.lines {
            keeper.clear();
        }
    }
}

/// Append a cell's glyph plus any combining marks to `text`.
fn push_cell(text: &mut String, cell: &Cell) {
    text.push(cell.c);
    if let Some(zerowidth) = cell.zerowidth() {
        text.extend(zerowidth);
    }
}

/// Translate `alacritty_terminal`'s cell flags into renderer facing ones.
fn run_flags(flags: Flags) -> RunFlags {
    let mut out = RunFlags::empty();
    out.set(RunFlags::BOLD, flags.contains(Flags::BOLD));
    out.set(RunFlags::ITALIC, flags.contains(Flags::ITALIC));
    out.set(RunFlags::UNDERLINE, flags.intersects(Flags::ALL_UNDERLINES));
    out.set(RunFlags::STRIKEOUT, flags.contains(Flags::STRIKEOUT));
    out.set(RunFlags::INVERSE, flags.contains(Flags::INVERSE));
    out.set(RunFlags::DIM, flags.contains(Flags::DIM));
    out.set(RunFlags::HIDDEN, flags.contains(Flags::HIDDEN));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(cols: u16, rows: u16) -> TerminalModel {
        TerminalModel::new(cols, rows, 100, TerminalTheme::dark())
    }

    #[test]
    fn osc52_writes_reach_the_clipboard_once_and_reads_are_refused() {
        let mut term = model(20, 5);
        // "hello" in base64, for the clipboard and then for the selection.
        term.feed(b"\x1b]52;c;aGVsbG8=\x07");
        assert_eq!(
            term.take_clipboard_write(),
            Some(ClipboardWrite {
                selection: false,
                text: "hello".to_owned()
            })
        );
        assert_eq!(term.take_clipboard_write(), None);
        term.feed(b"\x1b]52;p;aGVsbG8=\x07");
        assert!(
            term.take_clipboard_write()
                .is_some_and(|write| write.selection)
        );
        // A read asks for the clipboard back, and nothing answers it.
        term.feed(b"\x1b]52;c;?\x07");
        assert!(term.take_pty_output().is_empty());
    }

    #[test]
    fn dimensions_are_clamped() {
        let term = TerminalModel::new(0, 0, 0, TerminalTheme::dark());
        assert_eq!(term.size(), (1, 1));
        assert_eq!(term.snapshot().lines.len(), 1);
    }

    #[test]
    fn plain_text_lands_on_the_first_line() {
        let mut term = model(20, 5);
        term.feed(b"hello");

        let snapshot = term.snapshot();
        assert_eq!(snapshot.lines.len(), 5);
        assert_eq!(snapshot.lines[0].text(), "hello");
        assert_eq!(snapshot.cursor, CursorPos { line: 0, col: 5 });
        assert!(snapshot.cursor_visible);
    }

    #[test]
    fn identical_styles_are_merged_into_one_run() {
        let mut term = model(20, 3);
        term.feed(b"hello");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.runs.len(), 1);
        assert_eq!(line.runs[0].start_col, 0);
        assert_eq!(line.runs[0].text, "hello");
    }

    #[test]
    fn sgr_bold_red_is_reflected_in_the_run() {
        let mut term = model(20, 3);
        term.feed(b"\x1b[1;31mX");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.runs.len(), 1);
        let run = &line.runs[0];
        assert_eq!(run.text, "X");
        assert!(run.flags.contains(RunFlags::BOLD));
        // Bold promotes red to bright red.
        assert_eq!(run.fg, term.theme().ansi[9]);
        assert!(run.fg.r > 150 && run.fg.r > run.fg.g && run.fg.r > run.fg.b);
    }

    #[test]
    fn style_changes_split_runs() {
        let mut term = model(20, 3);
        term.feed(b"ab\x1b[31mcd");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.runs.len(), 2);
        assert_eq!(line.runs[0].text, "ab");
        assert_eq!(line.runs[0].start_col, 0);
        assert_eq!(line.runs[1].text, "cd");
        assert_eq!(line.runs[1].start_col, 2);
    }

    #[test]
    fn inverse_swaps_foreground_and_background() {
        let mut term = model(20, 3);
        term.feed(b"a\x1b[7mb");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.runs.len(), 2);

        let normal = &line.runs[0];
        let inverted = &line.runs[1];
        assert_eq!(normal.fg, term.theme().foreground);
        assert_eq!(normal.bg, term.theme().background);
        assert_eq!(inverted.fg, normal.bg);
        assert_eq!(inverted.bg, normal.fg);
        assert!(inverted.flags.contains(RunFlags::INVERSE));
    }

    #[test]
    fn hidden_paints_text_in_the_background_color() {
        let mut term = model(20, 3);
        term.feed(b"\x1b[8mX");

        let run = &term.snapshot().lines[0].runs[0];
        assert!(run.flags.contains(RunFlags::HIDDEN));
        assert_eq!(run.fg, run.bg);
    }

    #[test]
    fn erase_display_leaves_empty_lines() {
        let mut term = model(20, 4);
        term.feed(b"hello\r\nworld\r\n");
        assert!(!term.snapshot().lines[0].is_empty());

        term.feed(b"\x1b[2J");
        let snapshot = term.snapshot();
        assert_eq!(snapshot.lines.len(), 4);
        for line in &snapshot.lines {
            assert!(line.is_empty(), "expected blank line, got {:?}", line);
        }
    }

    #[test]
    fn resize_after_newlines_keeps_the_snapshot_consistent() {
        let mut term = model(20, 5);
        for i in 0..40 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }

        for (cols, rows) in [(40u16, 10u16), (10, 3), (1, 1), (80, 24), (20, 5)] {
            term.resize(cols, rows);
            let snapshot = term.snapshot();
            assert_eq!(snapshot.cols, cols);
            assert_eq!(snapshot.rows, rows);
            assert_eq!(snapshot.lines.len(), rows as usize);
            assert_eq!(term.size(), (cols, rows));
        }
    }

    #[test]
    fn scrollback_offset_moves_and_returns_to_the_bottom() {
        let mut term = model(20, 5);
        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }

        let snapshot = term.snapshot();
        assert_eq!(snapshot.display_offset, 0);
        assert!(
            snapshot.total_scrollback >= 5,
            "scrollback: {}",
            snapshot.total_scrollback
        );

        term.scroll_lines(5);
        assert_eq!(term.snapshot().display_offset, 5);

        term.scroll_lines(-2);
        assert_eq!(term.snapshot().display_offset, 3);

        term.scroll_to_bottom();
        assert_eq!(term.snapshot().display_offset, 0);
    }

    #[test]
    fn scrolled_viewport_shows_older_content() {
        let mut term = model(20, 5);
        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }

        let bottom = term.snapshot();
        term.scroll_lines(2);
        let scrolled = term.snapshot();

        // Scrolling up by two moves every visible row two positions down.
        assert_ne!(bottom.lines[0].text(), scrolled.lines[0].text());
        assert_eq!(bottom.lines[0].text(), scrolled.lines[2].text());
        assert_eq!(bottom.lines[1].text(), scrolled.lines[3].text());
    }

    #[test]
    fn lines_reach_back_into_the_history_by_absolute_row() {
        let mut term = model(20, 5);
        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }

        let position = term.scroll_position();
        // Thirty lines plus the empty row the cursor sits on, five of which are
        // on screen and the rest in the history.
        assert_eq!(position.history, 26);
        assert_eq!(position.rows, 5);

        // Row zero is the oldest line the history still holds ...
        assert_eq!(term.lines(0..1)[0].text(), "line 0");
        // ... and the bottom of the live screen is the last addressable row.
        let total = position.history + position.rows;
        let bottom = term.lines(total - 2..total);
        assert_eq!(bottom.len(), 2);
        assert_eq!(bottom[0].text(), "line 29");
        assert_eq!(bottom[1].text(), "");

        // The numbering does not move when the viewport does.
        term.scroll_lines(10);
        assert_eq!(term.lines(3..6)[0].text(), "line 3");

        // A range running past the end is clamped rather than refused, and one
        // that starts past it comes back empty.
        assert_eq!(term.lines(total - 1..total + 100).len(), 1);
        assert!(term.lines(total + 5..total + 9).is_empty());
        // A range that runs backwards asks for nothing; built from variables
        // because a literal one is something clippy refuses to let anybody
        // write on purpose.
        let (from, to) = (4, 2);
        assert!(term.lines(from..to).is_empty());
    }

    #[test]
    fn a_folded_line_marks_every_row_but_its_last() {
        let mut term = model(10, 5);
        // Twenty five characters over ten columns: two full rows the line runs
        // through and a third it ends on.
        term.feed(b"0123456789012345678901234\r\nshort");

        let snapshot = term.snapshot();
        assert_eq!(snapshot.lines[0].text(), "0123456789");
        assert!(snapshot.lines[0].wrapped);
        assert!(snapshot.lines[1].wrapped);
        // The row the line ends on stands on its own, and so does the one the
        // explicit newline started.
        assert_eq!(snapshot.lines[2].text(), "01234");
        assert!(!snapshot.lines[2].wrapped);
        assert_eq!(snapshot.lines[3].text(), "short");
        assert!(!snapshot.lines[3].wrapped);
        // An untouched row was never folded either.
        assert!(!snapshot.lines[4].wrapped);
    }

    #[test]
    fn a_folded_line_keeps_saying_so_from_the_history() {
        // A screen too short to hold the folded line, so its first rows are
        // pushed into the scrollback where a selection still reaches them.
        let mut term = model(10, 2);
        term.feed(b"0123456789012345678901234\r\ntail\r\n");

        let position = term.scroll_position();
        let rows = term.lines(0..position.history + position.rows);
        let folded: Vec<(String, bool)> = rows
            .iter()
            .map(|line| (line.text(), line.wrapped))
            .collect();
        assert_eq!(
            folded,
            vec![
                ("0123456789".to_owned(), true),
                ("0123456789".to_owned(), true),
                ("01234".to_owned(), false),
                ("tail".to_owned(), false),
                (String::new(), false),
            ]
        );
    }

    #[test]
    fn lines_and_the_snapshot_agree_about_the_visible_rows() {
        let mut term = model(20, 4);
        for i in 0..12 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }
        term.scroll_lines(3);

        let snapshot = term.snapshot();
        let top = snapshot.total_scrollback - snapshot.display_offset;
        let rows = term.lines(top..top + usize::from(snapshot.rows));
        assert_eq!(rows, snapshot.lines);
    }

    #[test]
    fn clearing_the_scrollback_keeps_the_screen_and_snaps_to_the_bottom() {
        let mut term = model(20, 5);
        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }
        term.feed(b"\x1b]0;rulogman\x07");
        let screen = term.snapshot().text();
        assert!(term.snapshot().total_scrollback > 0);

        // Scrolled away from the bottom first, so the snap back is observable.
        term.scroll_lines(4);
        assert_eq!(term.snapshot().display_offset, 4);

        term.clear_scrollback();

        let after = term.snapshot();
        assert_eq!(after.total_scrollback, 0);
        assert_eq!(after.display_offset, 0);
        assert_eq!(after.text(), screen);
        // Neither of these describes the output that was dropped.
        assert_eq!(term.title(), Some("rulogman"));
        assert_eq!(term.size(), (20, 5));
    }

    #[test]
    fn scrolling_beyond_the_history_is_clamped() {
        let mut term = model(20, 5);
        term.feed(b"just one line");

        term.scroll_lines(1000);
        assert_eq!(term.snapshot().display_offset, 0);

        term.scroll_lines(-1000);
        assert_eq!(term.snapshot().display_offset, 0);
    }

    #[test]
    fn osc_sets_and_resets_the_window_title() {
        let mut term = model(20, 5);
        assert_eq!(term.title(), None);

        term.feed(b"\x1b]0;rulogman\x07");
        assert_eq!(term.title(), Some("rulogman"));

        term.feed(b"\x1b]2;other\x1b\\");
        assert_eq!(term.title(), Some("other"));

        term.reset();
        assert_eq!(term.title(), None);
    }

    #[test]
    fn bel_raises_a_bell_that_is_taken_once() {
        let mut term = model(20, 5);
        assert!(!term.take_bell());

        term.feed(b"\x07");
        assert!(term.take_bell());
        // Taken means consumed: the caller has already drawn attention to the
        // window, and the next chunk of output must not do it again.
        assert!(!term.take_bell());

        // Several bells between two drains still ask for attention exactly
        // once; see [`SharedState::bell`].
        term.feed(b"one\x07two\x07");
        assert!(term.take_bell());
        assert!(!term.take_bell());

        // A `BEL` closing an `OSC` string is a terminator, not a bell: the
        // parser eats it before the emulator ever sees one.
        term.feed(b"\x1b]0;rulogman\x07");
        assert!(!term.take_bell());

        // A reset clears the screen and everything pending with it.
        term.feed(b"\x07");
        term.reset();
        assert!(!term.take_bell());
    }

    #[test]
    fn osc_7_and_1337_track_the_remote_directory() {
        let mut term = model(20, 5);
        assert_eq!(term.cwd(), None);

        assert!(term.feed(b"\x1b]7;file://remote/home/dennis\x07"));
        assert_eq!(term.cwd(), Some("/home/dennis"));

        // The same directory again is not a change.
        assert!(!term.feed(b"\x1b]7;file://remote/home/dennis\x07"));
        assert!(!term.feed(b"plain output\r\n"));
        assert_eq!(term.cwd(), Some("/home/dennis"));

        assert!(term.feed(b"\x1b]1337;CurrentDir=/var/log\x1b\\"));
        assert_eq!(term.cwd(), Some("/var/log"));

        term.reset();
        assert_eq!(term.cwd(), None);
    }

    #[test]
    fn a_directory_sequence_leaves_no_text_on_the_screen() {
        let mut term = model(40, 3);
        term.feed(b"a\x1b]7;file://h/tmp\x07b");

        assert_eq!(term.snapshot().lines[0].text(), "ab");
        assert_eq!(term.cwd(), Some("/tmp"));
    }

    #[test]
    fn a_directory_sequence_split_across_feeds_is_resumed() {
        let mut term = model(40, 3);
        assert!(!term.feed(b"\x1b]7;file://h/ho"));
        assert!(term.feed(b"me/x\x07done"));

        assert_eq!(term.cwd(), Some("/home/x"));
        assert_eq!(term.snapshot().lines[0].text(), "done");
    }

    #[test]
    fn modes_track_the_terminal_state() {
        let mut term = model(20, 5);
        assert_eq!(term.modes(), TermModes::default());

        term.feed(b"\x1b[?1h\x1b[?2004h");
        let modes = term.modes();
        assert!(modes.app_cursor);
        assert!(modes.bracketed_paste);

        term.feed(b"\x1b[?1l\x1b[?2004l");
        let modes = term.modes();
        assert!(!modes.app_cursor);
        assert!(!modes.bracketed_paste);
    }

    #[test]
    fn cursor_visibility_follows_dectcem_and_the_viewport() {
        let mut term = model(20, 5);
        assert!(term.snapshot().cursor_visible);

        term.feed(b"\x1b[?25l");
        assert!(!term.snapshot().cursor_visible);

        term.feed(b"\x1b[?25h");
        assert!(term.snapshot().cursor_visible);

        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }
        term.scroll_lines(10);
        assert!(!term.snapshot().cursor_visible);
        term.scroll_to_bottom();
        assert!(term.snapshot().cursor_visible);
    }

    /// Every non-blank row, scrollback included, oldest first.
    fn all_text(term: &TerminalModel) -> Vec<String> {
        let position = term.scroll_position();
        term.lines(0..position.history + position.rows)
            .iter()
            .map(TerminalLine::text)
            .map(|text| text.trim_end().to_owned())
            .filter(|text| !text.is_empty())
            .collect()
    }

    fn containing(word: &'static str) -> Option<LinePredicate> {
        Some(Rc::new(move |line: &str| line.contains(word)))
    }

    #[test]
    fn a_line_filter_redraws_the_scrollback_and_follows_new_lines() {
        let mut term = model(20, 3);
        term.keep_lines();
        for i in 0..6 {
            let level = if i % 2 == 0 { "ERROR" } else { "INFO" };
            term.feed(format!("{level} {i}\r\n").as_bytes());
        }
        assert!(term.set_line_filter(containing("ERROR")));
        assert!(term.is_line_filtered());
        assert_eq!(all_text(&term), ["ERROR 0", "ERROR 2", "ERROR 4"]);

        term.feed(b"INFO 6\r\nERROR 7\r\n");
        assert_eq!(
            all_text(&term),
            ["ERROR 0", "ERROR 2", "ERROR 4", "ERROR 7"]
        );

        assert!(term.set_line_filter(None));
        assert!(!term.is_line_filtered());
        assert_eq!(all_text(&term).len(), 8, "{:?}", all_text(&term));
    }

    #[test]
    fn a_line_filter_needs_the_lines_kept() {
        let mut term = model(20, 3);
        term.feed(b"ERROR 1\r\nINFO 2\r\n");
        assert!(!term.set_line_filter(containing("ERROR")));
        assert_eq!(all_text(&term), ["ERROR 1", "INFO 2"]);
    }

    #[test]
    fn a_line_filter_reads_a_legacy_charset_as_text() {
        let mut term = model(20, 3);
        term.set_charset(Charset::from_label_or_utf8("EUC-KR"));
        term.keep_lines();
        let mut stream = GREETING_EUC_KR.to_vec();
        stream.extend_from_slice(b"\r\nother\r\n");
        term.feed(&stream);
        assert!(term.set_line_filter(containing("안녕")));
        assert_eq!(all_text(&term), ["안녕하세요"]);
    }

    #[test]
    fn a_reset_forgets_the_kept_lines_but_not_the_filter() {
        let mut term = model(20, 3);
        term.keep_lines();
        term.set_line_filter(containing("ERROR"));
        term.feed(b"ERROR old\r\n");
        term.reset();
        assert!(term.is_line_filtered());
        term.feed(b"INFO new\r\nERROR new\r\n");
        term.set_line_filter(None);
        assert_eq!(all_text(&term), ["INFO new", "ERROR new"]);
    }

    #[test]
    fn reset_clears_screen_and_scrollback() {
        let mut term = model(20, 5);
        for i in 0..30 {
            term.feed(format!("line {i}\r\n").as_bytes());
        }
        assert!(term.snapshot().total_scrollback > 0);

        term.reset();
        let snapshot = term.snapshot();
        assert_eq!(snapshot.total_scrollback, 0);
        assert_eq!(snapshot.display_offset, 0);
        assert_eq!(term.size(), (20, 5));
        for line in &snapshot.lines {
            assert!(line.is_empty());
        }
    }

    #[test]
    fn wide_characters_keep_the_column_layout() {
        let mut term = model(20, 3);
        term.feed("한글x".as_bytes());

        let line = &term.snapshot().lines[0];
        // The spacer cells are dropped, so the text holds three characters ...
        assert_eq!(line.text(), "한글x");
        // ... and each wide character is a run of its own spanning two columns,
        // which is what puts `x` at column four.
        let spans: Vec<_> = line
            .runs
            .iter()
            .map(|run| (run.text.as_str(), run.start_col, run.cells))
            .collect();
        assert_eq!(spans, vec![("한", 0, 2), ("글", 2, 2), ("x", 4, 1)]);
    }

    #[test]
    fn non_ascii_cells_are_split_out_of_the_surrounding_ascii_run() {
        let mut term = model(20, 3);
        // A braille glyph between two stretches of ASCII: the ASCII cells merge
        // with each other but never with the cluster, whose fallback font may
        // advance by something other than one cell.
        term.feed("ab\u{2840}cd".as_bytes());

        let line = &term.snapshot().lines[0];
        let spans: Vec<_> = line
            .runs
            .iter()
            .map(|run| (run.text.as_str(), run.start_col, run.cells))
            .collect();
        assert_eq!(spans, vec![("ab", 0, 2), ("\u{2840}", 2, 1), ("cd", 3, 2)]);
        assert_eq!(line.text(), "ab\u{2840}cd");
    }

    #[test]
    fn narrow_private_use_glyphs_occupy_a_single_column_each() {
        let mut term = model(20, 3);
        // The powerline separators vim's airline draws sit in the private use
        // area and are one column wide, so each becomes its own run.
        term.feed("\u{e0b0}\u{e0b2}".as_bytes());

        let line = &term.snapshot().lines[0];
        let spans: Vec<_> = line
            .runs
            .iter()
            .map(|run| (run.text.as_str(), run.start_col, run.cells))
            .collect();
        assert_eq!(spans, vec![("\u{e0b0}", 0, 1), ("\u{e0b2}", 1, 1)]);
    }

    #[test]
    fn trigram_symbols_stay_narrow_like_the_deployed_wcwidth() {
        let mut term = model(20, 3);
        // Unicode 16 widened the trigram block to two columns, but glibc's
        // wcwidth and vim's own table still call it one. vim-airline draws
        // U+2630 in its default powerline status line, so the grid has to
        // advance by a single column or the line overflows onto the next row.
        term.feed("\u{2630}x".as_bytes());

        let line = &term.snapshot().lines[0];
        let spans: Vec<_> = line
            .runs
            .iter()
            .map(|run| (run.text.as_str(), run.start_col, run.cells))
            .collect();
        assert_eq!(spans, vec![("\u{2630}", 0, 1), ("x", 1, 1)]);
    }

    #[test]
    fn combining_marks_are_attached_to_the_base_character() {
        let mut term = model(20, 3);
        // `e` followed by a combining acute accent.
        term.feed("e\u{0301}".as_bytes());

        let line = &term.snapshot().lines[0];
        assert_eq!(line.text(), "e\u{0301}");
        // The mark makes the cell a cluster, so it holds one column on its own.
        assert_eq!(line.runs.len(), 1);
        assert_eq!(line.runs[0].cells, 1);
    }

    #[test]
    fn changing_the_theme_recolors_the_snapshot() {
        let mut term = model(20, 3);
        term.feed(b"x");
        assert_eq!(
            term.snapshot().lines[0].runs[0].fg,
            TerminalTheme::dark().foreground
        );

        term.set_theme(TerminalTheme::light());
        assert_eq!(
            term.snapshot().lines[0].runs[0].fg,
            TerminalTheme::light().foreground
        );
        assert_eq!(term.theme().background, TerminalTheme::light().background);
    }

    #[test]
    fn device_status_reports_are_queued_for_the_channel() {
        let mut term = model(20, 5);
        assert!(term.take_pty_output().is_empty());

        term.feed(b"\x1b[6n");
        assert_eq!(term.take_pty_output(), b"\x1b[1;1R");
        assert!(term.take_pty_output().is_empty());
    }

    /// The answer to a color query for `code`, the way xterm writes it.
    fn color_answer(code: &str, color: Rgb, terminator: &str) -> Vec<u8> {
        let Rgb { r, g, b } = color;
        format!("\x1b]{code};rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}{terminator}")
            .into_bytes()
    }

    #[test]
    fn color_queries_are_answered_from_the_scheme() {
        let mut term = model(20, 3);
        let theme = TerminalTheme::dark();

        term.feed(b"\x1b]10;?\x07");
        assert_eq!(
            term.take_pty_output(),
            color_answer("10", theme.foreground, "\x07")
        );
        term.feed(b"\x1b]11;?\x07");
        assert_eq!(
            term.take_pty_output(),
            color_answer("11", theme.background, "\x07")
        );
        term.feed(b"\x1b]12;?\x07");
        assert_eq!(
            term.take_pty_output(),
            color_answer("12", theme.cursor, "\x07")
        );
        // Answered with the terminator the question came in.
        term.feed(b"\x1b]4;1;?\x1b\\");
        assert_eq!(
            term.take_pty_output(),
            color_answer("4;1", theme.ansi[1], "\x1b\\")
        );
        // A slot past the 16 the scheme names: the xterm-256 cube.
        term.feed(b"\x1b]4;196;?\x07");
        assert_eq!(
            term.take_pty_output(),
            color_answer("4;196", Rgb::new(0xff, 0, 0), "\x07")
        );
    }

    #[test]
    fn color_answers_keep_their_place_among_the_other_replies() {
        let mut term = model(20, 3);
        let theme = TerminalTheme::dark();

        // The way programs probe for support: the color question, then a
        // Device Attributes query that every terminal answers.
        term.feed(b"\x1b[6n\x1b]11;?\x07\x1b[c\x1b]10;?\x07");
        let mut expected = b"\x1b[1;1R".to_vec();
        expected.extend(color_answer("11", theme.background, "\x07"));
        expected.extend_from_slice(b"\x1b[?6c");
        expected.extend(color_answer("10", theme.foreground, "\x07"));
        assert_eq!(term.take_pty_output(), expected);
    }

    #[test]
    fn a_question_split_across_feeds_is_answered_once_it_ends() {
        let mut term = model(20, 3);
        term.feed(b"\x1b]11;");
        assert!(term.take_pty_output().is_empty());
        term.feed(b"?\x07");
        assert_eq!(
            term.take_pty_output(),
            color_answer("11", TerminalTheme::dark().background, "\x07")
        );
    }

    #[test]
    fn redefined_colors_are_drawn_and_reported() {
        let mut term = model(20, 3);
        let red = Rgb::new(0x12, 0x34, 0x56);
        let white = Rgb::new(0xff, 0xff, 0xff);
        let black = Rgb::new(0, 0, 0);

        term.feed(b"\x1b]4;1;rgb:12/34/56\x07\x1b]11;#ffffff\x07\x1b]10;#000000\x07");
        term.feed(b"\x1b[31mr\x1b[0mx");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.runs[0].fg, red);
        assert_eq!(line.runs[1].fg, black);
        assert_eq!(line.runs[1].bg, white);

        // The pane paints its own surface with the redefined colors; the
        // scheme as configured is untouched.
        let palette = term.palette();
        assert_eq!(palette.background, white);
        assert_eq!(palette.foreground, black);
        assert_eq!(palette.ansi[1], red);
        assert_eq!(term.theme().background, TerminalTheme::dark().background);

        term.feed(b"\x1b]11;?\x07\x1b]4;1;?\x07");
        let mut expected = color_answer("11", white, "\x07");
        expected.extend(color_answer("4;1", red, "\x07"));
        assert_eq!(term.take_pty_output(), expected);
    }

    #[test]
    fn bold_and_dim_apply_on_top_of_redefined_colors() {
        let mut term = model(20, 3);
        let red = Rgb::new(0x90, 0x30, 0x30);
        let bright_red = Rgb::new(0xff, 0x80, 0x80);

        term.feed(b"\x1b]4;1;#903030;9;#ff8080\x07");
        term.feed(b"\x1b[1;31mb\x1b[0;2;31md\x1b[0;38;5;9mx");

        let runs = &term.snapshot().lines[0].runs;
        assert_eq!(runs[0].fg, bright_red);
        assert_eq!(runs[1].fg, Rgb::new(0x60, 0x20, 0x20));
        assert_eq!(runs[2].fg, bright_red);
        assert_eq!(term.palette().ansi[1], red);
    }

    #[test]
    fn a_redefined_cube_color_is_drawn() {
        let mut term = model(20, 3);
        term.feed(b"\x1b]4;196;#00ff00\x07\x1b[38;5;196mx");
        assert_eq!(term.snapshot().lines[0].runs[0].fg, Rgb::new(0, 0xff, 0));
    }

    #[test]
    fn resetting_a_redefined_color_brings_the_scheme_back() {
        let mut term = model(20, 3);
        let theme = TerminalTheme::dark();
        term.feed(b"\x1b]4;1;#010203;2;#040506\x07\x1b]10;#070809\x07\x1b]11;#0a0b0c\x07");
        term.feed(b"\x1b]12;#0d0e0f\x07");

        term.feed(b"\x1b]104;1\x07");
        let palette = term.palette();
        assert_eq!(palette.ansi[1], theme.ansi[1]);
        assert_eq!(palette.ansi[2], Rgb::new(4, 5, 6));

        // `OSC 104` with no index resets every indexed color.
        term.feed(b"\x1b]104\x07");
        assert_eq!(term.palette().ansi[2], theme.ansi[2]);
        assert_eq!(term.palette().foreground, Rgb::new(7, 8, 9));

        term.feed(b"\x1b]110\x07\x1b]111\x07\x1b]112\x07");
        let palette = term.palette();
        assert_eq!(palette.foreground, theme.foreground);
        assert_eq!(palette.background, theme.background);
        assert_eq!(palette.cursor, theme.cursor);
    }

    #[test]
    fn redefined_colors_outlive_a_scheme_change_but_not_a_reset() {
        let mut term = model(20, 3);
        let background = Rgb::new(0x10, 0x20, 0x30);
        term.feed(b"\x1b]11;#102030\x07");

        // Settings changes re-apply the scheme; the program's color stays.
        term.set_theme(TerminalTheme::light());
        let palette = term.palette();
        assert_eq!(palette.background, background);
        assert_eq!(palette.foreground, TerminalTheme::light().foreground);

        term.reset();
        assert_eq!(term.palette().background, TerminalTheme::light().background);
    }

    /// `안녕하세요` in EUC-KR.
    const GREETING_EUC_KR: [u8; 10] = [0xbe, 0xc8, 0xb3, 0xe7, 0xc7, 0xcf, 0xbc, 0xbc, 0xbf, 0xe4];

    fn euc_kr_model(cols: u16, rows: u16) -> TerminalModel {
        let mut term = model(cols, rows);
        term.set_charset(Charset::from_label_or_utf8("EUC-KR"));
        assert_eq!(term.charset().name(), "EUC-KR");
        term
    }

    #[test]
    fn a_legacy_charset_is_decoded_before_the_emulator_sees_it() {
        let mut term = euc_kr_model(20, 3);
        term.feed(&GREETING_EUC_KR);

        assert_eq!(term.snapshot().lines[0].text(), "안녕하세요");
    }

    #[test]
    fn a_legacy_character_split_across_feeds_is_resumed() {
        let mut term = euc_kr_model(20, 3);
        // The split lands between the two bytes of `하`, which is what a chunk
        // boundary on a real link does sooner or later.
        term.feed(&GREETING_EUC_KR[..5]);
        term.feed(&GREETING_EUC_KR[5..]);

        let text = term.snapshot().lines[0].text();
        assert_eq!(text, "안녕하세요");
        assert!(!text.contains('\u{fffd}'), "got {text:?}");
    }

    #[test]
    fn escape_sequences_survive_a_legacy_charset_decoder() {
        let mut term = euc_kr_model(20, 3);
        term.feed(b"\x1b[31m");
        term.feed(&GREETING_EUC_KR[..4]);
        term.feed(b"\x1b[0mx");

        let line = &term.snapshot().lines[0];
        assert_eq!(line.text(), "안녕x");
        // The color was applied to the decoded text, and reset after it.
        assert_eq!(line.runs[0].fg, term.theme().ansi[1]);
        assert_eq!(line.runs[2].text, "x");
        assert_eq!(line.runs[2].fg, term.theme().foreground);
    }

    #[test]
    fn a_legacy_charset_still_tracks_the_remote_directory() {
        // The decoder runs first precisely so that this works: the tracker only
        // accepts a UTF-8 payload.
        let mut term = euc_kr_model(40, 3);
        let mut bytes = b"\x1b]7;file://h/tmp/".to_vec();
        bytes.extend_from_slice(&GREETING_EUC_KR[..4]);
        bytes.push(0x07);
        assert!(term.feed(&bytes));

        assert_eq!(term.cwd(), Some("/tmp/안녕"));
    }

    #[test]
    fn locally_generated_text_bypasses_the_charset_decoder() {
        let mut term = euc_kr_model(40, 3);
        // rulogman's own notices are UTF-8 whatever the host speaks.
        term.feed_str("rulogman: 실패\r\n");
        term.feed(&GREETING_EUC_KR[..4]);

        let snapshot = term.snapshot();
        assert_eq!(snapshot.lines[0].text(), "rulogman: 실패");
        // And the host's stream picks up where it was, undisturbed.
        assert_eq!(snapshot.lines[1].text(), "안녕");
    }

    #[test]
    fn a_reset_drops_a_pending_partial_character() {
        let mut term = euc_kr_model(20, 3);
        term.feed(&GREETING_EUC_KR[..1]);
        term.reset();
        // The lead byte is gone, so these four bytes are two whole characters
        // rather than one broken one followed by them.
        term.feed(&GREETING_EUC_KR[..4]);

        assert_eq!(term.charset().name(), "EUC-KR");
        assert_eq!(term.snapshot().lines[0].text(), "안녕");
    }

    #[test]
    fn the_default_charset_leaves_the_byte_path_alone() {
        let mut term = model(20, 3);
        assert_eq!(term.charset(), Charset::UTF8);
        term.feed("안녕".as_bytes());
        assert_eq!(term.snapshot().lines[0].text(), "안녕");

        // Even a UTF-8 character split across feeds, which `vte` resumes itself.
        let mut term = model(20, 3);
        let bytes = "안".as_bytes();
        term.feed(&bytes[..2]);
        term.feed(&bytes[2..]);
        assert_eq!(term.snapshot().lines[0].text(), "안");
    }

    #[test]
    fn split_escape_sequences_are_resumed_across_feeds() {
        let mut term = model(20, 3);
        term.feed(b"\x1b[1");
        term.feed(b";31m");
        term.feed(b"Z");

        let run = &term.snapshot().lines[0].runs[0];
        assert_eq!(run.text, "Z");
        assert!(run.flags.contains(RunFlags::BOLD));
    }
}

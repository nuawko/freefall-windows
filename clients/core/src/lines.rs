//! The command lines the brain sends in `computer.commands`, the same grammar
//! as the Python and Swift parsers:
//!
//! ```text
//! move X Y            click X Y [left|right|middle] [xN]    double X Y
//! drag X1 Y1 X2 Y2    scroll X Y DX DY                       type "text"
//! press KEY[+KEY]     hold KEY | release KEY                 wait MS
//! press #N            type #N "text"                         focus #N
//! open "App or folder"
//! inspect/say/done/note/task/point ...   (no input: acknowledged as noop)
//!
//! Draw lines (overlay, never post input):
//! box X Y W H ["label"] | box #N ["label"]   circle X Y R ["label"] | circle #N
//! ellipse X Y W H ["label"] | ellipse #N     line X1 Y1 X2 Y2
//! arrow X1 Y1 X2 Y2 ["label"] | arrow #N     stroke X1 Y1 X2 Y2 ...
//! step K X Y ["label"] | step K #N           label X Y "text" | label #N "text"
//! card X Y "text" | card #N "text"           text X Y "text"
//! pen X Y DX DY ... | marker X Y DX DY ...
//! erase @id | erase X Y W H                  clear
//! answer "markdown" | answer #N "..." | answer X Y "..."
//! ```
//!
//! The brain strips bullets, backticks and `click(...)` brackets, then sends
//! most lines as the model wrote them: `hotkey ctrl+t`, `click 10, 20` and
//! `type hello` arrive like that and must mean here what the brain checked.
//! Element lines always arrive in the form above.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// Draw shapes (overlay only, never post input). See `x-draw` in
/// protocol/freefall-protocol.v1.json and docs/draw.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawShape {
    Box,
    Highlight,
    Circle,
    Ellipse,
    Line,
    Arrow,
    Stroke,
    Step,
    Label,
    Card,
    Text,
    Pen,
    Marker,
    Erase,
    Answer,
    Clear,
}

impl DrawShape {
    pub fn as_str(&self) -> &'static str {
        match self {
            DrawShape::Box => "box",
            DrawShape::Highlight => "highlight",
            DrawShape::Circle => "circle",
            DrawShape::Ellipse => "ellipse",
            DrawShape::Line => "line",
            DrawShape::Arrow => "arrow",
            DrawShape::Stroke => "stroke",
            DrawShape::Step => "step",
            DrawShape::Label => "label",
            DrawShape::Card => "card",
            DrawShape::Text => "text",
            DrawShape::Pen => "pen",
            DrawShape::Marker => "marker",
            DrawShape::Erase => "erase",
            DrawShape::Answer => "answer",
            DrawShape::Clear => "clear",
        }
    }

    /// Shapes that also take `#N` (an element of the turn's table).
    pub fn takes_element(&self) -> bool {
        matches!(
            self,
            DrawShape::Box
                | DrawShape::Highlight
                | DrawShape::Circle
                | DrawShape::Ellipse
                | DrawShape::Arrow
                | DrawShape::Step
                | DrawShape::Label
                | DrawShape::Card
                | DrawShape::Answer
        )
    }

    pub fn takes_label(&self) -> bool {
        matches!(
            self,
            DrawShape::Box
                | DrawShape::Highlight
                | DrawShape::Circle
                | DrawShape::Ellipse
                | DrawShape::Arrow
                | DrawShape::Step
        )
    }

    pub fn needs_text(&self) -> bool {
        matches!(
            self,
            DrawShape::Label | DrawShape::Card | DrawShape::Text | DrawShape::Answer
        )
    }

    pub fn takes_width(&self) -> bool {
        matches!(
            self,
            DrawShape::Line
                | DrawShape::Arrow
                | DrawShape::Stroke
                | DrawShape::Pen
                | DrawShape::Marker
                | DrawShape::Box
                | DrawShape::Highlight
                | DrawShape::Circle
                | DrawShape::Ellipse
        )
    }

    pub fn takes_icon(&self) -> bool {
        matches!(
            self,
            DrawShape::Label | DrawShape::Card | DrawShape::Step | DrawShape::Answer
        )
    }

    pub fn paced(&self) -> bool {
        matches!(self, DrawShape::Stroke | DrawShape::Pen | DrawShape::Marker)
    }
}

/// A parsed draw command.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawCommand {
    pub shape: DrawShape,
    /// Frame pixels as written: box/ellipse/erase X Y W H, circle X Y R,
    /// line/arrow X1 Y1 X2 Y2, stroke X1 Y1 X2 Y2 ..., pen/marker X Y DX DY ...,
    /// step/label/card/text/answer X Y. Empty with `element` or for `answer "..."`.
    pub nums: Vec<i64>,
    /// `#N` element reference, when used instead of coordinates.
    pub element: Option<u32>,
    /// K of `step K ...`.
    pub step: Option<u32>,
    /// The label, or the text of label, card, text and answer.
    pub text: Option<String>,
    /// `@id` name for replace/erase.
    pub id: Option<String>,
    /// `color=NAME` or `color=#RRGGBB[AA]`.
    pub color: Option<String>,
    /// `keep` stays until erased or cleared.
    pub keep: bool,
    /// `icon=NAME` (SF Symbol name on macOS; other clients may show none).
    pub icon: Option<String>,
    /// `width=N` (1-24 pt).
    pub width: Option<u32>,
    /// `speed=N|slow|normal|fast` (points per second for ink).
    pub speed: Option<u32>,
    /// `straight` (an arrow without its curve).
    pub straight: bool,
}

pub const MAX_LABEL: usize = 120;
pub const MAX_TEXT: usize = 120;
pub const MAX_CARD: usize = 600;
pub const MAX_ANSWER: usize = 4000;
pub const MAX_STROKE_POINTS: usize = 48;
pub const MAX_INK_MOVES: usize = 64;
pub const MAX_STEP: u32 = 99;
pub const MAX_WIDTH: u32 = 24;
pub const MIN_SPEED: u32 = 50;
pub const MAX_SPEED: u32 = 4000;

pub const SPEED_PRESETS: &[(&str, u32)] = &[("slow", 300), ("normal", 700), ("fast", 1600)];

pub const COLORS: &[&str] = &[
    "red", "orange", "yellow", "green", "mint", "teal", "cyan", "blue", "indigo", "purple", "pink", "brown",
    "gray", "white", "black",
];

#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    Move {
        x: i64,
        y: i64,
    },
    Click {
        x: i64,
        y: i64,
        button: Button,
        count: u32,
    },
    Double {
        x: i64,
        y: i64,
    },
    Drag {
        x1: i64,
        y1: i64,
        x2: i64,
        y2: i64,
    },
    Scroll {
        x: i64,
        y: i64,
        dx: i64,
        dy: i64,
    },
    Type {
        text: String,
    },
    Press {
        keys: Vec<String>,
    },
    Hold {
        key: String,
    },
    Release {
        key: String,
    },
    Wait {
        ms: u64,
    },
    PressElement {
        n: u32,
    },
    TypeElement {
        n: u32,
        text: String,
    },
    FocusElement {
        n: u32,
    },
    /// Open or bring forward an app, or open a folder, by name. Posts no input
    /// events, but it acts.
    Open {
        target: String,
    },
    /// say, done, note, task, inspect, point: nothing is posted.
    NoInput {
        verb: String,
    },
    /// Draw on the overlay: shapes, ink and the answer card. Never posts input.
    Draw(DrawCommand),
}

pub const MAX_TYPE_CHARS: usize = 2_000;
pub const MAX_WAIT_MS: u64 = 10_000;
pub const MAX_OPEN_CHARS: usize = 200;

impl Line {
    pub fn is_element(&self) -> bool {
        matches!(
            self,
            Line::PressElement { .. } | Line::TypeElement { .. } | Line::FocusElement { .. }
        )
    }
    /// The frame-pixel point a pointer line acts on (first point for drag).
    pub fn point(&self) -> Option<(i64, i64)> {
        match *self {
            Line::Move { x, y } | Line::Click { x, y, .. } | Line::Double { x, y } | Line::Scroll { x, y, .. } => {
                Some((x, y))
            }
            Line::Drag { x1, y1, .. } => Some((x1, y1)),
            _ => None,
        }
    }
    pub fn posts_input(&self) -> bool {
        !matches!(self, Line::NoInput { .. } | Line::Wait { .. } | Line::Draw(_))
    }
}

/// Arguments, separated by spaces or commas.
fn tokens(rest: &str) -> impl Iterator<Item = &str> {
    rest.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
}

/// A whole or decimal number in the i32 range, rounded half to even like the
/// Python and Swift parsers. No exponents.
fn int(tok: Option<&str>) -> Result<i64, String> {
    let t = tok.ok_or("missing number")?;
    let unsigned = t.strip_prefix('-').unwrap_or(t);
    let (whole, part) = unsigned.split_once('.').unwrap_or((unsigned, "0"));
    if [whole, part]
        .iter()
        .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("not a number".into());
    }
    let v = t.parse::<f64>().map_err(|_| "not a number")?;
    if !(i32::MIN as f64..=i32::MAX as f64).contains(&v) {
        return Err("number out of range".into());
    }
    Ok(v.round_ties_even() as i64)
}

/// `#N` and what follows it.
fn element_id(rest: &str) -> Result<(u32, &str), String> {
    let digits = rest.strip_prefix('#').ok_or("missing #N")?;
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    let (n, tail) = digits.split_at(end);
    match n.parse::<u32>() {
        Ok(n) if (1..=100_000).contains(&n) && !tail.starts_with(is_word) => Ok((n, tail.trim())),
        _ => Err("bad element id".into()),
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_quoted(s: &str) -> bool {
    s.len() >= 2 && s.starts_with(['"', '\'']) && s.chars().next() == s.chars().last()
}

/// The text of a line: quoted (`"` or `'`, with `\\ \" \' \n \t` escapes) or as
/// written. An unknown escape stays as it is, so the client types exactly the
/// text the brain checked.
fn unquote(s: &str) -> Result<String, String> {
    let s = s.trim();
    let Some(quote) = s.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
        return Ok(s.into());
    };
    let mut escaped = false;
    let closed = s[1..].chars().any(|c| {
        let end = !escaped && c == quote;
        escaped = !escaped && c == '\\';
        end
    });
    if !closed {
        return Err("unterminated string".into());
    }
    if !is_quoted(s) {
        return Ok(s.into());
    }
    let mut out = String::new();
    let mut chars = s[1..s.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(c @ ('"' | '\'' | '\\')) => out.push(c),
            Some(c) => out.extend(['\\', c]),
            None => out.push('\\'),
        }
    }
    Ok(out)
}

fn typed(text: String) -> Result<String, String> {
    match text.chars().count() {
        0 => Err("type needs text".into()),
        n if n > MAX_TYPE_CHARS => Err("text too long".into()),
        _ => Ok(text),
    }
}

/// `cmd+shift+t`, `ctrl + t`, `cmd++` (cmd and "+").
fn combo(rest: &str) -> Result<Vec<String>, String> {
    if !rest.contains('+') {
        return Ok(vec![tokens(rest).next().ok_or("missing key")?.to_ascii_lowercase()]);
    }
    let text = rest.split_whitespace().collect::<String>().to_ascii_lowercase();
    let mut keys: Vec<String> = text.split('+').map(String::from).collect();
    if text.ends_with("++") {
        keys.truncate(keys.len() - 2);
        keys.push("+".into());
    }
    if keys.iter().any(String::is_empty) {
        return Err("empty key in combo".into());
    }
    Ok(keys)
}

/// Other names the brain accepts for a verb and sends on unchanged.
fn canonical(verb: &str) -> &str {
    match verb {
        "doubleclick" | "double_click" | "dblclick" => "double",
        "rightclick" | "right_click" => "click",
        "mouse_move" | "hover" => "move",
        "key" | "hotkey" | "keypress" => "press",
        "sleep" => "wait",
        "finish" => "done",
        "write" => "type",
        v => v,
    }
}

pub fn parse(line: &str) -> Result<Line, String> {
    let line = line.trim();
    let end = line
        .find(|c: char| !(c.is_ascii_alphabetic() || c == '_'))
        .unwrap_or(line.len());
    let (word, rest) = line.split_at(end);
    if rest.starts_with(is_word) {
        return Err(format!(
            "unknown verb {}",
            line.split_whitespace().next().unwrap_or_default()
        ));
    }
    let word = word.to_ascii_lowercase();
    let right = matches!(word.as_str(), "rightclick" | "right_click");
    let verb = canonical(&word);
    let rest = rest.trim();
    if verb == "focus" || (matches!(verb, "press" | "click" | "type") && rest.starts_with('#')) {
        return element(verb, right, rest);
    }
    let quoted = rest.strip_prefix(':').unwrap_or(rest); // `type: "text"` is accepted too
    let mut toks = tokens(rest);
    Ok(match verb {
        "move" => Line::Move {
            x: int(toks.next())?,
            y: int(toks.next())?,
        },
        "click" => {
            let (x, y) = (int(toks.next())?, int(toks.next())?);
            let mut button = if right { Button::Right } else { Button::Left };
            let mut count = 1;
            for t in toks {
                match t.to_ascii_lowercase().as_str() {
                    "left" => button = Button::Left,
                    "right" => button = Button::Right,
                    "middle" => button = Button::Middle,
                    "x1" => count = 1,
                    "x2" => count = 2,
                    "x3" => count = 3,
                    _ => return Err(format!("unknown click option {t}")),
                }
            }
            Line::Click { x, y, button, count }
        }
        "double" => Line::Double {
            x: int(toks.next())?,
            y: int(toks.next())?,
        },
        "drag" => Line::Drag {
            x1: int(toks.next())?,
            y1: int(toks.next())?,
            x2: int(toks.next())?,
            y2: int(toks.next())?,
        },
        "scroll" => Line::Scroll {
            x: int(toks.next())?,
            y: int(toks.next())?,
            dx: int(toks.next())?,
            dy: int(toks.next())?,
        },
        "type" => Line::Type {
            text: typed(unquote(quoted)?)?,
        },
        "press" => Line::Press { keys: combo(rest)? },
        "hold" | "release" => {
            let mut key = toks.next().ok_or("missing key")?.to_ascii_lowercase();
            if key == "mouse" {
                // hold mouse [left|right|middle] / release mouse [...]: a button, left by default.
                let button = toks
                    .next()
                    .map(str::to_ascii_lowercase)
                    .unwrap_or_else(|| "left".into());
                if !matches!(button.as_str(), "left" | "right" | "middle") {
                    return Err(format!("unknown mouse button {button:?}"));
                }
                key = format!("mouse_{button}");
            }
            if verb == "hold" {
                Line::Hold { key }
            } else {
                Line::Release { key }
            }
        }
        "wait" => match int(toks.next())? {
            ms if (0..=MAX_WAIT_MS as i64).contains(&ms) => Line::Wait { ms: ms as u64 },
            _ => return Err("wait out of range".into()),
        },
        "open" => {
            let target = unquote(quoted)?;
            if target.trim().is_empty()
                || target.chars().count() > MAX_OPEN_CHARS
                || target.chars().any(char::is_control)
            {
                return Err("open needs an app or folder name".into());
            }
            Line::Open { target }
        }
        "inspect" | "say" | "done" | "note" | "task" | "point" => Line::NoInput { verb: verb.into() },
        "box" | "highlight" | "circle" | "ellipse" | "line" | "arrow" | "stroke" | "step" | "label" | "card"
        | "text" | "pen" | "marker" | "erase" | "answer" | "clear" => {
            return parse_draw(verb, rest);
        }
        "" => return Err("empty line".into()),
        other => return Err(format!("unknown verb {other}")),
    })
}

/// Split on spaces and commas outside quotes.
fn draw_tokens(rest: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() || c == ',' {
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            let mut token = String::new();
            token.push(c);
            let mut escaped = false;
            let mut closed = false;
            for c2 in chars.by_ref() {
                token.push(c2);
                if escaped {
                    escaped = false;
                } else if c2 == '\\' {
                    escaped = true;
                } else if c2 == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err("unterminated quoted string".into());
            }
            out.push(token);
        } else {
            let mut token = String::new();
            token.push(c);
            for c2 in chars.by_ref() {
                if c2.is_whitespace() || c2 == ',' {
                    break;
                }
                token.push(c2);
            }
            out.push(token);
        }
    }
    Ok(out)
}

fn is_number(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.') && s.matches('.').count() <= 1
}

fn parse_number(s: &str) -> Option<i64> {
    if !is_number(s) {
        return None;
    }
    let v: f64 = s.parse().ok()?;
    if v < i32::MIN as f64 || v > i32::MAX as f64 {
        return None;
    }
    Some(v.round_ties_even() as i64)
}

fn parse_element_ref(s: &str) -> Option<u32> {
    let digits = s.strip_prefix('#')?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u32 = digits.parse().ok()?;
    if (1..=100_000).contains(&n) {
        Some(n)
    } else {
        None
    }
}

fn is_quoted_str(s: &str) -> bool {
    s.len() >= 2 && (s.starts_with('"') || s.starts_with('\'')) && s.chars().next() == s.chars().last()
}

fn parse_draw(verb: &str, rest: &str) -> Result<Line, String> {
    let shape = match verb {
        "box" => DrawShape::Box,
        "highlight" => DrawShape::Highlight,
        "circle" => DrawShape::Circle,
        "ellipse" => DrawShape::Ellipse,
        "line" => DrawShape::Line,
        "arrow" => DrawShape::Arrow,
        "stroke" => DrawShape::Stroke,
        "step" => DrawShape::Step,
        "label" => DrawShape::Label,
        "card" => DrawShape::Card,
        "text" => DrawShape::Text,
        "pen" => DrawShape::Pen,
        "marker" => DrawShape::Marker,
        "erase" => DrawShape::Erase,
        "answer" => DrawShape::Answer,
        "clear" => DrawShape::Clear,
        _ => return Err(format!("unknown draw verb {verb}")),
    };

    // Apply aliases
    let shape = match shape {
        DrawShape::Box => DrawShape::Box,
        s => s,
    };

    if shape == DrawShape::Clear {
        if !rest.trim().is_empty() {
            return Err("clear takes no arguments".into());
        }
        return Ok(Line::Draw(DrawCommand {
            shape,
            nums: vec![],
            element: None,
            step: None,
            text: None,
            id: None,
            color: None,
            keep: false,
            icon: None,
            width: None,
            speed: None,
            straight: false,
        }));
    }

    let toks = draw_tokens(rest)?;
    if toks.is_empty() {
        return Err(format!("{verb} needs arguments"));
    }

    let mut nums: Vec<i64> = Vec::new();
    let mut element: Option<u32> = None;
    let mut step: Option<u32> = None;
    let mut text: Option<String> = None;
    let mut id: Option<String> = None;
    let mut color: Option<String> = None;
    let mut keep = false;
    let mut icon: Option<String> = None;
    let mut width: Option<u32> = None;
    let mut speed: Option<u32> = None;
    let mut straight = false;

    let mut i = 0;

    // Step number for step shape
    if shape == DrawShape::Step {
        if i >= toks.len() {
            return Err("step needs K X Y or K #N".into());
        }
        let k = parse_number(&toks[i]).ok_or("step needs a number K")?;
        if k < 1 || k > MAX_STEP as i64 {
            return Err(format!("step number must be 1-{MAX_STEP}"));
        }
        step = Some(k as u32);
        i += 1;
    }

    // Element reference or numbers
    if i < toks.len() {
        if let Some(el) = parse_element_ref(&toks[i]) {
            if !shape.takes_element() {
                return Err(format!("{verb} takes coordinates, not #N"));
            }
            element = Some(el);
            i += 1;
        } else {
            // Parse numbers
            while i < toks.len() {
                if let Some(n) = parse_number(&toks[i]) {
                    nums.push(n);
                    i += 1;
                } else {
                    break;
                }
            }
        }
    }

    // Text (quoted string)
    if i < toks.len() && is_quoted_str(&toks[i]) {
        let raw = &toks[i];
        let unquoted = unquote(raw)?;
        if shape.needs_text() || shape.takes_label() {
            text = Some(unquoted);
            i += 1;
        } else {
            return Err(format!("{verb} takes no text"));
        }
    }

    // Options
    while i < toks.len() {
        let opt = &toks[i];
        if opt.starts_with('@') {
            let name = &opt[1..];
            if name.is_empty() || name.len() > 24 || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                return Err(format!("bad id {opt}: 1-24 letters, digits, - or _"));
            }
            id = Some(name.to_string());
        } else if opt == "keep" {
            keep = true;
        } else if opt == "straight" && shape == DrawShape::Arrow {
            straight = true;
        } else if let Some((key, value)) = opt.split_once('=') {
            match key.to_lowercase().as_str() {
                "color" | "colour" => {
                    let c = value.to_lowercase();
                    if COLORS.contains(&c.as_str()) || (c.starts_with('#') && (c.len() == 7 || c.len() == 9)) {
                        color = Some(c);
                    } else {
                        return Err(format!("unknown color {value}"));
                    }
                }
                "icon" => {
                    if !shape.takes_icon() {
                        return Err(format!("{verb} takes no icon"));
                    }
                    if value.len() > 48 || !value.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_') {
                        return Err(format!("bad icon {value}"));
                    }
                    if value == "apple.logo" || value == "applelogo" {
                        return Err(format!("icon {value} is not allowed"));
                    }
                    icon = Some(value.to_string());
                }
                "width" => {
                    if !shape.takes_width() {
                        return Err(format!("{verb} takes no width"));
                    }
                    let w = parse_number(value).ok_or("width needs a number")?;
                    if w < 1 || w > MAX_WIDTH as i64 {
                        return Err(format!("width must be 1-{MAX_WIDTH}"));
                    }
                    width = Some(w as u32);
                }
                "speed" => {
                    if !shape.paced() {
                        return Err(format!("{verb} takes no speed"));
                    }
                    let s = match value.to_lowercase().as_str() {
                        "slow" => Some(300),
                        "normal" => Some(700),
                        "fast" => Some(1600),
                        _ => parse_number(value).map(|n| n as u32),
                    };
                    match s {
                        Some(sp) if sp >= MIN_SPEED && sp <= MAX_SPEED => speed = Some(sp),
                        _ => return Err(format!("speed must be slow, normal, fast or {MIN_SPEED}-{MAX_SPEED}")),
                    }
                }
                "id" => {
                    if value.is_empty() || value.len() > 24 || !value.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                        return Err(format!("bad id {value}"));
                    }
                    id = Some(value.to_string());
                }
                _ => return Err(format!("unknown {verb} option {key}")),
            }
        } else if COLORS.contains(&opt.to_lowercase().as_str()) {
            color = Some(opt.to_lowercase());
        } else {
            return Err(format!("unknown {verb} option {opt}"));
        }
        i += 1;
    }

    // Validate geometry
    if element.is_none() {
        match shape {
            DrawShape::Box | DrawShape::Highlight | DrawShape::Ellipse => {
                if nums.len() != 4 {
                    return Err(format!("{verb} needs X Y W H or #N"));
                }
                if nums[2] <= 0 || nums[3] <= 0 {
                    return Err(format!("{verb} needs positive W H"));
                }
            }
            DrawShape::Circle => {
                if nums.len() != 3 {
                    return Err(format!("{verb} needs X Y R"));
                }
                if nums[2] <= 0 {
                    return Err(format!("{verb} needs a positive R"));
                }
            }
            DrawShape::Line | DrawShape::Arrow => {
                if nums.len() != 4 {
                    return Err(format!("{verb} needs X1 Y1 X2 Y2"));
                }
                if nums[0] == nums[2] && nums[1] == nums[3] {
                    return Err(format!("{verb} needs two different points"));
                }
            }
            DrawShape::Stroke => {
                if nums.len() < 4 || nums.len() > 2 * MAX_STROKE_POINTS || nums.len() % 2 != 0 {
                    return Err(format!("stroke needs 2-48 points: X1 Y1 X2 Y2 ..."));
                }
            }
            DrawShape::Pen | DrawShape::Marker => {
                if nums.len() < 4 || nums.len() > 2 + 2 * MAX_INK_MOVES || nums.len() % 2 != 0 {
                    return Err(format!("{verb} needs X Y then 1-{MAX_INK_MOVES} moves DX DY"));
                }
            }
            DrawShape::Step => {
                if nums.len() != 2 {
                    return Err("step needs K X Y or K #N".into());
                }
            }
            DrawShape::Label | DrawShape::Card | DrawShape::Text => {
                if nums.len() != 2 {
                    return Err(format!("{verb} needs X Y \"text\" or #N \"text\""));
                }
                if text.is_none() {
                    return Err(format!("{verb} needs text"));
                }
            }
            DrawShape::Erase => {
                if nums.is_empty() {
                    if id.is_none() {
                        return Err("erase needs @id or X Y W H".into());
                    }
                } else if nums.len() != 4 {
                    return Err("erase needs @id or X Y W H".into());
                }
            }
            DrawShape::Answer => {
                if nums.len() != 0 && nums.len() != 2 {
                    return Err("answer needs \"text\" (answer \"...\", answer #N \"...\", answer X Y \"...\")".into());
                }
                if text.is_none() {
                    return Err("answer needs text".into());
                }
            }
            DrawShape::Clear => {}
        }
    }

    // Validate text lengths
    if let Some(ref t) = text {
        let len = t.chars().count();
        match shape {
            DrawShape::Label => {
                if len > MAX_LABEL {
                    return Err(format!("label text longer than {MAX_LABEL} chars"));
                }
            }
            DrawShape::Card => {
                if len > MAX_CARD {
                    return Err(format!("card text longer than {MAX_CARD} chars"));
                }
            }
            DrawShape::Text => {
                if len > MAX_TEXT {
                    return Err(format!("text longer than {MAX_TEXT} chars"));
                }
            }
            DrawShape::Answer => {
                if len > MAX_ANSWER {
                    return Err(format!("answer text longer than {MAX_ANSWER} chars"));
                }
            }
            _ => {}
        }
    }

    Ok(Line::Draw(DrawCommand {
        shape,
        nums,
        element,
        step,
        text,
        id,
        color,
        keep,
        icon,
        width,
        speed,
        straight,
    }))
}

/// `press #N`, `click #N`, `type #N "text"`, `focus #N`.
fn element(verb: &str, right: bool, rest: &str) -> Result<Line, String> {
    let (n, tail) = element_id(rest)?;
    if verb == "type" {
        if !is_quoted(tail) {
            return Err("type #N needs quoted text".into());
        }
        return Ok(Line::TypeElement {
            n,
            text: typed(unquote(tail)?)?,
        });
    }
    if right || !tail.is_empty() {
        return Err(format!("{verb} #N takes no options"));
    }
    Ok(if verb == "focus" {
        Line::FocusElement { n }
    } else {
        Line::PressElement { n }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_demo_script_and_elements() {
        assert_eq!(parse("move 640 360").unwrap(), Line::Move { x: 640, y: 360 });
        assert_eq!(
            parse("click 640 360 right x2").unwrap(),
            Line::Click {
                x: 640,
                y: 360,
                button: Button::Right,
                count: 2
            }
        );
        assert_eq!(
            parse(r#"type "hello \"you\"\n""#).unwrap(),
            Line::Type {
                text: "hello \"you\"\n".into()
            }
        );
        assert_eq!(
            parse("press cmd+Space").unwrap(),
            Line::Press {
                keys: vec!["cmd".into(), "space".into()]
            }
        );
        assert_eq!(parse("press #3").unwrap(), Line::PressElement { n: 3 });
        assert_eq!(parse("click #3").unwrap(), Line::PressElement { n: 3 });
        assert_eq!(
            parse(r#"type #2 "Jev""#).unwrap(),
            Line::TypeElement {
                n: 2,
                text: "Jev".into()
            }
        );
        assert_eq!(parse("focus #9").unwrap(), Line::FocusElement { n: 9 });
        assert_eq!(
            parse(r#"say "This is a dry run.""#).unwrap(),
            Line::NoInput { verb: "say".into() }
        );
        assert_eq!(parse("drag 1 2 3 4").unwrap().point(), Some((1, 2)));
        assert_eq!(parse("hold Control").unwrap(), Line::Hold { key: "control".into() });
        assert_eq!(
            parse("hold mouse").unwrap(),
            Line::Hold {
                key: "mouse_left".into()
            }
        );
        assert_eq!(
            parse("hold mouse right").unwrap(),
            Line::Hold {
                key: "mouse_right".into()
            }
        );
        assert_eq!(
            parse("release mouse").unwrap(),
            Line::Release {
                key: "mouse_left".into()
            }
        );
        assert_eq!(parse("release all").unwrap(), Line::Release { key: "all".into() });
        assert!(parse("hold mouse sideways").is_err());
    }

    /// Lines the Python parser accepts and sends on unchanged.
    #[test]
    fn reads_lines_as_models_write_them() {
        let click = |x, y, button| Line::Click { x, y, button, count: 1 };
        assert_eq!(parse("CLICK 10, 20").unwrap(), click(10, 20, Button::Left));
        assert_eq!(parse("click 10.6 20.5").unwrap(), click(11, 20, Button::Left)); // half to even
        assert_eq!(parse("right_click 3 4").unwrap(), click(3, 4, Button::Right));
        assert_eq!(parse("double_click 3 4").unwrap(), Line::Double { x: 3, y: 4 });
        assert_eq!(parse("hover 3 4").unwrap(), Line::Move { x: 3, y: 4 });
        assert_eq!(parse("sleep 250 ms").unwrap(), Line::Wait { ms: 250 });
        for (line, keys) in [
            ("hotkey ctrl + t", ["ctrl", "t"]),
            ("press cmd++", ["cmd", "+"]),
            ("press cmd+,", ["cmd", ","]),
        ] {
            assert_eq!(
                parse(line).unwrap(),
                Line::Press {
                    keys: keys.map(String::from).into()
                },
                "{line}"
            );
        }
        for (line, text) in [
            ("type hello", "hello"),
            ("write 'hi'", "hi"),
            (r#"type: "a""#, "a"),
            (r#"type "it\'s""#, "it's"),
            (r#"type "C:\dir""#, r"C:\dir"),
            (r#"type "a" b"#, r#""a" b"#),
        ] {
            assert_eq!(parse(line).unwrap(), Line::Type { text: text.into() }, "{line}");
        }
    }

    #[test]
    fn parses_open() {
        let open = parse(r#"open "Notepad""#).unwrap();
        assert_eq!(
            open,
            Line::Open {
                target: "Notepad".into()
            }
        );
        assert!(open.posts_input(), "open acts, so the mode gate applies");
    }

    #[test]
    fn rejects_malformed_lines() {
        for bad in [
            "",
            "click",
            "click 1",
            "click 1 2 sideways",
            "click 1 2 x9",
            "click 1e3 2",
            "click1 2",
            r#"type "cut off"#,
            r#"type """#,
            "press",
            "press a++b",
            "press +",
            "focus 3",
            "press #0",
            "press #3 x2",
            "right_click #3",
            "type #2 hello",
            "hold mouse sideways",
            "wait 99999",
            "scroll 0 0 0 2147483648",
            r#"open """#,
            "open \"a\nb\"",
            "rm -rf /",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let long = format!("type \"{}\"", "a".repeat(MAX_TYPE_CHARS + 1));
        assert!(parse(&long).is_err());
    }

    #[test]
    fn parses_draw_commands() {
        // Box with coordinates
        let draw = parse("box 10 10 50 20").unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Box);
                assert_eq!(d.nums, vec![10, 10, 50, 20]);
            }
            _ => panic!("expected Draw"),
        }

        // Box with element reference
        let draw = parse("box #5").unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Box);
                assert_eq!(d.element, Some(5));
            }
            _ => panic!("expected Draw"),
        }

        // Circle with label and color
        let draw = parse(r#"circle 100 100 30 "Save" color=red"#).unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Circle);
                assert_eq!(d.nums, vec![100, 100, 30]);
                assert_eq!(d.text, Some("Save".to_string()));
                assert_eq!(d.color, Some("red".to_string()));
            }
            _ => panic!("expected Draw"),
        }

        // Arrow with options
        let draw = parse(r#"arrow 10 80 40 18 "Go" straight width=3"#).unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Arrow);
                assert_eq!(d.nums, vec![10, 80, 40, 18]);
                assert_eq!(d.text, Some("Go".to_string()));
                assert!(d.straight);
                assert_eq!(d.width, Some(3));
            }
            _ => panic!("expected Draw"),
        }

        // Step
        let draw = parse(r#"step 2 40 40 "Then this""#).unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Step);
                assert_eq!(d.step, Some(2));
                assert_eq!(d.nums, vec![40, 40]);
                assert_eq!(d.text, Some("Then this".to_string()));
            }
            _ => panic!("expected Draw"),
        }

        // Label with icon
        let draw = parse(r#"label 30 30 "Here" icon=star.fill"#).unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Label);
                assert_eq!(d.nums, vec![30, 30]);
                assert_eq!(d.text, Some("Here".to_string()));
                assert_eq!(d.icon, Some("star.fill".to_string()));
            }
            _ => panic!("expected Draw"),
        }

        // Pen with speed
        let draw = parse("pen 10 10 20 0 0 20 speed=fast width=3").unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Pen);
                assert_eq!(d.nums, vec![10, 10, 20, 0, 0, 20]);
                assert_eq!(d.speed, Some(1600));
                assert_eq!(d.width, Some(3));
            }
            _ => panic!("expected Draw"),
        }

        // Erase by id
        let draw = parse("erase @mydrawing").unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Erase);
                assert_eq!(d.id, Some("mydrawing".to_string()));
            }
            _ => panic!("expected Draw"),
        }

        // Clear
        let draw = parse("clear").unwrap();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Clear);
            }
            _ => panic!("expected Draw"),
        }

        // Answer
        let draw = parse("answer \"# Hello\\nWorld\"").unwrap();
        let is_no_input = !draw.posts_input();
        match draw {
            Line::Draw(d) => {
                assert_eq!(d.shape, DrawShape::Answer);
                assert_eq!(d.text, Some("# Hello\nWorld".to_string()));
            }
            _ => panic!("expected Draw"),
        }

        // Draw commands don't post input
        assert!(is_no_input);
    }

    #[test]
    fn rejects_malformed_draw_commands() {
        for bad in [
            "box",           // missing arguments
            "box 10 10",     // not enough numbers
            "box 10 10 50",  // not enough numbers
            "circle 10 10",  // not enough numbers
            "circle 10 10 -5", // negative radius
            "line 10 10 10 10", // same points
            "step 0 10 10",  // step out of range
            "step 100 10 10", // step out of range
            "label 10 10",   // missing text
            "card 10 10",    // missing text
            "text 10 10",    // missing text
            "answer",        // missing text
            "erase",         // missing @id or coordinates
            "box #5 extra",  // element takes no extra args
            "line #5",       // line doesn't take element
            "box 10 10 50 20 color=unknown", // unknown color
            "box 10 10 50 20 width=0", // width out of range
            "box 10 10 50 20 width=25", // width out of range
            "pen 10 10 speed=10", // speed out of range
            "label 10 10 \"test\" icon=apple.logo", // refused icon
            "clear extra",   // clear takes no arguments
        ] {
            assert!(parse(bad).is_err(), "expected error for: {bad}");
        }
    }
}

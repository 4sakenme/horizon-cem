use std::collections::HashMap;
use std::f32::consts::PI;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityVar {
    Time,
    Age,
    LimbSwing,
    LimbSpeed,
    HeadYaw,
    HeadPitch,
    SwingProgress,
    IsSprinting,
    IsSneaking,
    IsSwimming,
    IsRiding,
    IsHurt,
    Health,
    // Common Fresh Animations / EMF variables
    IsJumping,
    IsGliding,
    IsInWater,
    IsOnGround,
    IsFirstPersonHand,
    IsRightHanded,
    IsUsingItem,
    IsSwingingRightArm,
    IsSwingingLeftArm,
    IsBlocking,
    IsPaused,
    FrameCounter,
    HurtTime,
    DeathTime,
    MaxHealth,
    RenderShadow,
    Unknown,
}

impl EntityVar {
    pub fn from_name(name: &str) -> Self {
        match name {
            "time" => Self::Time,
            "age" => Self::Age,
            "limb_swing" => Self::LimbSwing,
            "limb_speed" => Self::LimbSpeed,
            "head_yaw" => Self::HeadYaw,
            "head_pitch" => Self::HeadPitch,
            "swing_progress" => Self::SwingProgress,
            "is_sprinting" => Self::IsSprinting,
            "is_sneaking" => Self::IsSneaking,
            "is_swimming" => Self::IsSwimming,
            "is_riding" => Self::IsRiding,
            "is_hurt" => Self::IsHurt,
            "health" => Self::Health,
            "is_jumping" => Self::IsJumping,
            "is_gliding" => Self::IsGliding,
            "is_in_water" => Self::IsInWater,
            "is_on_ground" => Self::IsOnGround,
            "is_first_person_hand" => Self::IsFirstPersonHand,
            "is_right_handed" => Self::IsRightHanded,
            "is_using_item" => Self::IsUsingItem,
            "is_swinging_right_arm" => Self::IsSwingingRightArm,
            "is_swinging_left_arm" => Self::IsSwingingLeftArm,
            "is_blocking" => Self::IsBlocking,
            "is_paused" => Self::IsPaused,
            "frame_counter" => Self::FrameCounter,
            "hurt_time" => Self::HurtTime,
            "death_time" => Self::DeathTime,
            "max_health" => Self::MaxHealth,
            "render_shadow" => Self::RenderShadow,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartProp {
    Rx,
    Ry,
    Rz,
    Tx,
    Ty,
    Tz,
    Sx,
    Sy,
    Sz,
    Visible,
}

impl PartProp {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "rx" => Some(Self::Rx),
            "ry" => Some(Self::Ry),
            "rz" => Some(Self::Rz),
            "tx" => Some(Self::Tx),
            "ty" => Some(Self::Ty),
            "tz" => Some(Self::Tz),
            "sx" => Some(Self::Sx),
            "sy" => Some(Self::Sy),
            "sz" => Some(Self::Sz),
            "visible" => Some(Self::Visible),
            _ => None,
        }
    }
}

/// Maps `var.*`, `varb.*`, and part names to dense `u16` indices at compile time.
#[derive(Debug, Default, Clone)]
pub struct SymbolTable {
    vars: HashMap<String, u16>,
    var_names: Vec<String>,
    varbs: HashMap<String, u16>,
    varb_names: Vec<String>,
    parts: HashMap<String, u16>,
    part_names: Vec<String>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern_var(&mut self, name: &str) -> u16 {
        if let Some(&id) = self.vars.get(name) {
            return id;
        }
        let id = self.var_names.len() as u16;
        self.vars.insert(name.to_string(), id);
        self.var_names.push(name.to_string());
        id
    }

    pub fn intern_varb(&mut self, name: &str) -> u16 {
        if let Some(&id) = self.varbs.get(name) {
            return id;
        }
        let id = self.varb_names.len() as u16;
        self.varbs.insert(name.to_string(), id);
        self.varb_names.push(name.to_string());
        id
    }

    pub fn intern_part(&mut self, name: &str) -> u16 {
        if let Some(&id) = self.parts.get(name) {
            return id;
        }
        let id = self.part_names.len() as u16;
        self.parts.insert(name.to_string(), id);
        self.part_names.push(name.to_string());
        id
    }

    pub fn part_id(&self, name: &str) -> Option<u16> {
        self.parts.get(name).copied()
    }

    pub fn var_count(&self) -> usize {
        self.var_names.len()
    }

    pub fn varb_count(&self) -> usize {
        self.varb_names.len()
    }

    pub fn part_count(&self) -> usize {
        self.part_names.len()
    }

    pub fn part_names(&self) -> &[String] {
        &self.part_names
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    PushConst(f32),
    LoadEntity(EntityVar),
    LoadVar(u16),
    LoadVarBool(u16),
    LoadPartProp(u16, PartProp),
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,
    Not,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Abs,
    Sqrt,
    Exp,
    Pow,
    Round,
    Floor,
    Ceil,
    Min(u8),
    Max(u8),
    Clamp,
    Lerp,
    ToRad,
    ToDeg,
    WrapRad,
    Between,
    In(u8),
    Random(u8),
    JumpIfFalse(usize),
    JumpIfTrue(usize),
    Jump(usize),
}

#[derive(Debug, Clone)]
pub struct CompiledExpr {
    pub ops: Vec<Op>,
}

pub trait EvalContext {
    fn entity_var(&self, var: EntityVar) -> f32;
    fn var(&self, id: u16) -> f32;
    fn varb(&self, id: u16) -> f32;
    fn part_prop(&self, part_id: u16, prop: PartProp) -> f32;
}

#[derive(Debug, Clone)]
pub struct CompileError {
    pub message: String,
    pub pos: usize,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "compile error at {}: {}", self.pos, self.message)
    }
}

impl std::error::Error for CompileError {}

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Number(f32),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    LParen,
    RParen,
    Comma,
    NbtStub,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    pos: usize,
}

fn tokenize(input: &str) -> Result<Vec<Token>, CompileError> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut tokens = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        match b {
            b'+' => {
                tokens.push(Token { kind: TokenKind::Plus, pos: start });
                i += 1;
            }
            b'-' => {
                tokens.push(Token { kind: TokenKind::Minus, pos: start });
                i += 1;
            }
            b'*' => {
                tokens.push(Token { kind: TokenKind::Star, pos: start });
                i += 1;
            }
            b'/' => {
                tokens.push(Token { kind: TokenKind::Slash, pos: start });
                i += 1;
            }
            b'%' => {
                tokens.push(Token { kind: TokenKind::Percent, pos: start });
                i += 1;
            }
            b'(' => {
                tokens.push(Token { kind: TokenKind::LParen, pos: start });
                i += 1;
            }
            b')' => {
                tokens.push(Token { kind: TokenKind::RParen, pos: start });
                i += 1;
            }
            b',' => {
                tokens.push(Token { kind: TokenKind::Comma, pos: start });
                i += 1;
            }
            b'!' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    tokens.push(Token { kind: TokenKind::NotEq, pos: start });
                    i += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Bang, pos: start });
                    i += 1;
                }
            }
            b'=' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    tokens.push(Token { kind: TokenKind::EqEq, pos: start });
                    i += 2;
                } else {
                    return Err(CompileError {
                        message: "unexpected '=' (expected '==')".to_string(),
                        pos: start,
                    });
                }
            }
            b'<' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    tokens.push(Token { kind: TokenKind::Le, pos: start });
                    i += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Lt, pos: start });
                    i += 1;
                }
            }
            b'>' => {
                if bytes.get(i + 1) == Some(&b'=') {
                    tokens.push(Token { kind: TokenKind::Ge, pos: start });
                    i += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Gt, pos: start });
                    i += 1;
                }
            }
            b'&' => {
                if bytes.get(i + 1) == Some(&b'&') {
                    tokens.push(Token { kind: TokenKind::AndAnd, pos: start });
                    i += 2;
                } else {
                    return Err(CompileError {
                        message: "unexpected '&' (expected '&&')".to_string(),
                        pos: start,
                    });
                }
            }
            b'|' => {
                if bytes.get(i + 1) == Some(&b'|') {
                    tokens.push(Token { kind: TokenKind::OrOr, pos: start });
                    i += 2;
                } else {
                    return Err(CompileError {
                        message: "unexpected '|' (expected '||')".to_string(),
                        pos: start,
                    });
                }
            }
            b'0'..=b'9' | b'.' => {
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                    i += 1;
                    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                        i += 1;
                    }
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let s = &input[start..i];
                let val: f32 = s.parse().map_err(|_| CompileError {
                    message: format!("invalid number '{s}'"),
                    pos: start,
                })?;
                tokens.push(Token {
                    kind: TokenKind::Number(val),
                    pos: start,
                });
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
                let ident = &input[start..i];
                if ident == "nbt" {
                    let mut j = i;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if bytes.get(j) == Some(&b'(') {
                        j += 1;
                        let mut depth = 1usize;
                        while j < bytes.len() && depth > 0 {
                            match bytes[j] {
                                b'(' => depth += 1,
                                b')' => depth -= 1,
                                _ => {}
                            }
                            j += 1;
                        }
                        if depth != 0 {
                            return Err(CompileError {
                                message: "unclosed nbt(...)".to_string(),
                                pos: start,
                            });
                        }
                        tokens.push(Token {
                            kind: TokenKind::NbtStub,
                            pos: start,
                        });
                        i = j;
                        continue;
                    }
                }
                tokens.push(Token {
                    kind: TokenKind::Ident(ident.to_string()),
                    pos: start,
                });
            }
            other => {
                return Err(CompileError {
                    message: format!("unexpected character '{}'", other as char),
                    pos: start,
                });
            }
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        pos: input.len(),
    });
    Ok(tokens)
}

struct Compiler<'a> {
    tokens: Vec<Token>,
    pos: usize,
    ops: Vec<Op>,
    syms: &'a mut SymbolTable,
}

impl<'a> Compiler<'a> {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: &TokenKind) -> Result<(), CompileError> {
        let tok = self.peek().clone();
        if &tok.kind == expected {
            self.advance();
            Ok(())
        } else {
            Err(CompileError {
                message: format!("expected {:?}, got {:?}", expected, tok.kind),
                pos: tok.pos,
            })
        }
    }

    fn parse_expr(&mut self) -> Result<(), CompileError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<(), CompileError> {
        self.parse_and()?;
        while self.peek().kind == TokenKind::OrOr {
            self.advance();
            let jmp_true = self.ops.len();
            self.ops.push(Op::JumpIfTrue(0));
            self.parse_and()?;
            let jmp_end = self.ops.len();
            self.ops.push(Op::Jump(0));
            let true_target = self.ops.len();
            self.ops.push(Op::PushConst(1.0));
            let end_target = self.ops.len();
            self.ops[jmp_true] = Op::JumpIfTrue(true_target);
            self.ops[jmp_end] = Op::Jump(end_target);
        }
        Ok(())
    }

    fn parse_and(&mut self) -> Result<(), CompileError> {
        self.parse_eq()?;
        while self.peek().kind == TokenKind::AndAnd {
            self.advance();
            let jmp_false = self.ops.len();
            self.ops.push(Op::JumpIfFalse(0));
            self.parse_eq()?;
            let jmp_end = self.ops.len();
            self.ops.push(Op::Jump(0));
            let false_target = self.ops.len();
            self.ops.push(Op::PushConst(0.0));
            let end_target = self.ops.len();
            self.ops[jmp_false] = Op::JumpIfFalse(false_target);
            self.ops[jmp_end] = Op::Jump(end_target);
        }
        Ok(())
    }

    fn parse_eq(&mut self) -> Result<(), CompileError> {
        self.parse_cmp()?;
        loop {
            match self.peek().kind {
                TokenKind::EqEq => {
                    self.advance();
                    self.parse_cmp()?;
                    self.ops.push(Op::Eq);
                }
                TokenKind::NotEq => {
                    self.advance();
                    self.parse_cmp()?;
                    self.ops.push(Op::Ne);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_cmp(&mut self) -> Result<(), CompileError> {
        self.parse_add()?;
        loop {
            match self.peek().kind {
                TokenKind::Lt => {
                    self.advance();
                    self.parse_add()?;
                    self.ops.push(Op::Lt);
                }
                TokenKind::Le => {
                    self.advance();
                    self.parse_add()?;
                    self.ops.push(Op::Le);
                }
                TokenKind::Gt => {
                    self.advance();
                    self.parse_add()?;
                    self.ops.push(Op::Gt);
                }
                TokenKind::Ge => {
                    self.advance();
                    self.parse_add()?;
                    self.ops.push(Op::Ge);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_add(&mut self) -> Result<(), CompileError> {
        self.parse_mul()?;
        loop {
            match self.peek().kind {
                TokenKind::Plus => {
                    self.advance();
                    self.parse_mul()?;
                    self.ops.push(Op::Add);
                }
                TokenKind::Minus => {
                    self.advance();
                    self.parse_mul()?;
                    self.ops.push(Op::Sub);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_mul(&mut self) -> Result<(), CompileError> {
        self.parse_unary()?;
        loop {
            match self.peek().kind {
                TokenKind::Star => {
                    self.advance();
                    self.parse_unary()?;
                    self.ops.push(Op::Mul);
                }
                TokenKind::Slash => {
                    self.advance();
                    self.parse_unary()?;
                    self.ops.push(Op::Div);
                }
                TokenKind::Percent => {
                    self.advance();
                    self.parse_unary()?;
                    self.ops.push(Op::Mod);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_unary(&mut self) -> Result<(), CompileError> {
        match self.peek().kind {
            TokenKind::Plus => {
                self.advance();
                self.parse_unary()
            }
            TokenKind::Minus => {
                self.advance();
                self.parse_unary()?;
                self.ops.push(Op::Neg);
                Ok(())
            }
            TokenKind::Bang => {
                self.advance();
                self.parse_unary()?;
                self.ops.push(Op::Not);
                Ok(())
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<(), CompileError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Number(n) => {
                self.ops.push(Op::PushConst(n));
                Ok(())
            }
            // shortcut: EMF `nbt(...)` uses non-math selector syntax (`raw:iregex:...`); stub to 0.0 until Horizon exposes entity NBT to render hooks.
            TokenKind::NbtStub => {
                self.ops.push(Op::PushConst(0.0));
                Ok(())
            }
            TokenKind::LParen => {
                self.parse_expr()?;
                self.expect(&TokenKind::RParen)
            }
            TokenKind::Ident(name) => {
                if self.peek().kind == TokenKind::LParen {
                    self.parse_call(&name, tok.pos)
                } else {
                    self.emit_ident(&name);
                    Ok(())
                }
            }
            other => Err(CompileError {
                message: format!("unexpected token {other:?}"),
                pos: tok.pos,
            }),
        }
    }

    fn emit_ident(&mut self, name: &str) {
        match name {
            "pi" => self.ops.push(Op::PushConst(PI)),
            "true" => self.ops.push(Op::PushConst(1.0)),
            "false" => self.ops.push(Op::PushConst(0.0)),
            _ if name.starts_with("var.") => {
                let id = self.syms.intern_var(name);
                self.ops.push(Op::LoadVar(id));
            }
            _ if name.starts_with("varb.") => {
                let id = self.syms.intern_varb(name);
                self.ops.push(Op::LoadVarBool(id));
            }
            _ => {
                if let Some((part, prop_str)) = name.rsplit_once('.') {
                    if let Some(prop) = PartProp::from_name(prop_str) {
                        let part_id = self.syms.intern_part(part);
                        self.ops.push(Op::LoadPartProp(part_id, prop));
                        return;
                    }
                }
                self.ops.push(Op::LoadEntity(EntityVar::from_name(name)));
            }
        }
    }

    fn parse_call(&mut self, name: &str, call_pos: usize) -> Result<(), CompileError> {
        self.expect(&TokenKind::LParen)?;

        if name == "if" {
            return self.parse_if_call(call_pos);
        }

        let mut argc = 0u8;
        if self.peek().kind != TokenKind::RParen {
            loop {
                self.parse_expr()?;
                argc = argc.saturating_add(1);
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen)?;

        let op = match (name, argc) {
            ("sin", 1) => Op::Sin,
            ("cos", 1) => Op::Cos,
            ("tan", 1) => Op::Tan,
            ("asin", 1) => Op::Asin,
            ("acos", 1) => Op::Acos,
            ("atan", 1) => Op::Atan,
            ("atan2", 2) => Op::Atan2,
            ("abs", 1) => Op::Abs,
            ("sqrt", 1) => Op::Sqrt,
            ("exp", 1) => Op::Exp,
            ("pow", 2) => Op::Pow,
            ("round", 1) => Op::Round,
            ("floor", 1) => Op::Floor,
            ("ceil", 1) => Op::Ceil,
            ("min", n) if n >= 1 => Op::Min(n),
            ("max", n) if n >= 1 => Op::Max(n),
            ("clamp", 3) => Op::Clamp,
            ("lerp", 3) => Op::Lerp,
            ("torad", 1) => Op::ToRad,
            ("todeg", 1) => Op::ToDeg,
            ("wraprad", 1) => Op::WrapRad,
            ("between", 3) => Op::Between,
            ("in", n) if n >= 2 => Op::In(n),
            ("random", n) if n <= 1 => Op::Random(n),
            _ => {
                return Err(CompileError {
                    message: format!("unknown function '{name}' with {argc} args"),
                    pos: call_pos,
                });
            }
        };
        self.ops.push(op);
        Ok(())
    }

    /// Compiles `if(cond1, val1, [cond2, val2, ...], else_val)` with short-circuit jumps.
    fn parse_if_call(&mut self, call_pos: usize) -> Result<(), CompileError> {
        let mut end_jumps = Vec::new();
        loop {
            self.parse_expr()?;
            if self.peek().kind == TokenKind::RParen {
                // Odd trailing argument: this is the `else_val` (or single-arg `if(x)`).
                self.advance();
                break;
            }
            self.expect(&TokenKind::Comma)?;
            let jmp_false = self.ops.len();
            self.ops.push(Op::JumpIfFalse(0));

            self.parse_expr()?;
            let jmp_end = self.ops.len();
            self.ops.push(Op::Jump(0));
            end_jumps.push(jmp_end);

            let false_target = self.ops.len();
            self.ops[jmp_false] = Op::JumpIfFalse(false_target);

            if self.peek().kind == TokenKind::Comma {
                self.advance();
            } else if self.peek().kind == TokenKind::RParen {
                // Even args: no explicit fallback -> default 0.0.
                self.advance();
                self.ops.push(Op::PushConst(0.0));
                break;
            } else {
                return Err(CompileError {
                    message: "expected ',' or ')' in if(...)".to_string(),
                    pos: call_pos,
                });
            }
        }
        let end_target = self.ops.len();
        for j in end_jumps {
            self.ops[j] = Op::Jump(end_target);
        }
        Ok(())
    }
}

pub fn compile(input: &str, syms: &mut SymbolTable) -> Result<CompiledExpr, CompileError> {
    let tokens = tokenize(input)?;
    let mut compiler = Compiler {
        tokens,
        pos: 0,
        ops: Vec::new(),
        syms,
    };
    compiler.parse_expr()?;
    if compiler.peek().kind != TokenKind::Eof {
        let tok = compiler.peek();
        return Err(CompileError {
            message: format!("unexpected trailing token {:?}", tok.kind),
            pos: tok.pos,
        });
    }
    Ok(CompiledExpr { ops: compiler.ops })
}

#[inline]
fn pop(stack: &mut Vec<f32>) -> f32 {
    stack.pop().unwrap_or(0.0)
}

impl CompiledExpr {
    pub fn eval(&self, ctx: &dyn EvalContext, stack: &mut Vec<f32>) -> f32 {
        stack.clear();
        let mut pc = 0usize;
        while pc < self.ops.len() {
            match self.ops[pc] {
                Op::PushConst(v) => stack.push(v),
                Op::LoadEntity(ev) => stack.push(ctx.entity_var(ev)),
                Op::LoadVar(id) => stack.push(ctx.var(id)),
                Op::LoadVarBool(id) => stack.push(ctx.varb(id)),
                Op::LoadPartProp(pid, prop) => stack.push(ctx.part_prop(pid, prop)),
                Op::Add => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(a + b);
                }
                Op::Sub => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(a - b);
                }
                Op::Mul => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(a * b);
                }
                Op::Div => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if b == 0.0 { 0.0 } else { a / b });
                }
                Op::Mod => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if b == 0.0 { 0.0 } else { a % b });
                }
                Op::Neg => {
                    let a = pop(stack);
                    stack.push(-a);
                }
                Op::Not => {
                    let a = pop(stack);
                    stack.push(if a == 0.0 { 1.0 } else { 0.0 });
                }
                Op::Eq => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if (a - b).abs() < 1e-6 { 1.0 } else { 0.0 });
                }
                Op::Ne => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if (a - b).abs() >= 1e-6 { 1.0 } else { 0.0 });
                }
                Op::Lt => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if a < b { 1.0 } else { 0.0 });
                }
                Op::Le => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if a <= b { 1.0 } else { 0.0 });
                }
                Op::Gt => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if a > b { 1.0 } else { 0.0 });
                }
                Op::Ge => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(if a >= b { 1.0 } else { 0.0 });
                }
                Op::Sin => {
                    let a = pop(stack);
                    stack.push(a.sin());
                }
                Op::Cos => {
                    let a = pop(stack);
                    stack.push(a.cos());
                }
                Op::Tan => {
                    let a = pop(stack);
                    stack.push(a.tan());
                }
                Op::Asin => {
                    let a = pop(stack);
                    stack.push(a.clamp(-1.0, 1.0).asin());
                }
                Op::Acos => {
                    let a = pop(stack);
                    stack.push(a.clamp(-1.0, 1.0).acos());
                }
                Op::Atan => {
                    let a = pop(stack);
                    stack.push(a.atan());
                }
                Op::Atan2 => {
                    let x = pop(stack);
                    let y = pop(stack);
                    stack.push(y.atan2(x));
                }
                Op::Abs => {
                    let a = pop(stack);
                    stack.push(a.abs());
                }
                Op::Sqrt => {
                    let a = pop(stack);
                    stack.push(if a <= 0.0 { 0.0 } else { a.sqrt() });
                }
                Op::Exp => {
                    let a = pop(stack);
                    stack.push(a.exp());
                }
                Op::Pow => {
                    let b = pop(stack);
                    let a = pop(stack);
                    stack.push(a.powf(b));
                }
                Op::Round => {
                    let a = pop(stack);
                    stack.push(a.round());
                }
                Op::Floor => {
                    let a = pop(stack);
                    stack.push(a.floor());
                }
                Op::Ceil => {
                    let a = pop(stack);
                    stack.push(a.ceil());
                }
                Op::Min(n) => {
                    let mut best = pop(stack);
                    for _ in 1..n {
                        best = best.min(pop(stack));
                    }
                    stack.push(best);
                }
                Op::Max(n) => {
                    let mut best = pop(stack);
                    for _ in 1..n {
                        best = best.max(pop(stack));
                    }
                    stack.push(best);
                }
                Op::Clamp => {
                    let hi = pop(stack);
                    let lo = pop(stack);
                    let x = pop(stack);
                    stack.push(if lo <= hi { x.clamp(lo, hi) } else { x });
                }
                Op::Lerp => {
                    let b = pop(stack);
                    let a = pop(stack);
                    let t = pop(stack);
                    stack.push(a + t * (b - a));
                }
                Op::ToRad => {
                    let a = pop(stack);
                    stack.push(a.to_radians());
                }
                Op::ToDeg => {
                    let a = pop(stack);
                    stack.push(a.to_degrees());
                }
                Op::WrapRad => {
                    let a = pop(stack);
                    let two_pi = 2.0 * PI;
                    let mut r = (a + PI).rem_euclid(two_pi) - PI;
                    if r >= PI {
                        r -= two_pi;
                    }
                    stack.push(r);
                }
                Op::Between => {
                    let hi = pop(stack);
                    let lo = pop(stack);
                    let x = pop(stack);
                    stack.push(if x >= lo && x <= hi { 1.0 } else { 0.0 });
                }
                Op::In(n) => {
                    let arg_count = (n - 1) as usize;
                    let start = stack.len().saturating_sub(arg_count);
                    let mut matched = false;
                    // Target is right below the candidate arguments.
                    let target_idx = start.saturating_sub(1);
                    let target = stack.get(target_idx).copied().unwrap_or(0.0);
                    for &cand in &stack[start..] {
                        if (target - cand).abs() < 1e-6 {
                            matched = true;
                        }
                    }
                    stack.truncate(target_idx);
                    stack.push(if matched { 1.0 } else { 0.0 });
                }
                Op::Random(n) => {
                    let seed = if n == 1 { pop(stack).to_bits() } else { 0x9E37_79B9 };
                    let h = seed.wrapping_mul(0x85EB_CA6B).rotate_left(13);
                    stack.push((h as f32) / (u32::MAX as f32));
                }
                Op::JumpIfFalse(target) => {
                    if pop(stack) == 0.0 {
                        pc = target;
                        continue;
                    }
                }
                Op::JumpIfTrue(target) => {
                    if pop(stack) != 0.0 {
                        pc = target;
                        continue;
                    }
                }
                Op::Jump(target) => {
                    pc = target;
                    continue;
                }
            }
            pc += 1;
        }
        let res = pop(stack);
        if res.is_finite() { res } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCtx {
        time: f32,
        limb_swing: f32,
        limb_speed: f32,
        is_sprinting: bool,
        vars: Vec<f32>,
        varbs: Vec<f32>,
    }

    impl EvalContext for TestCtx {
        fn entity_var(&self, var: EntityVar) -> f32 {
            match var {
                EntityVar::Time => self.time,
                EntityVar::LimbSwing => self.limb_swing,
                EntityVar::LimbSpeed => self.limb_speed,
                EntityVar::IsSprinting => {
                    if self.is_sprinting { 1.0 } else { 0.0 }
                }
                _ => 0.0,
            }
        }
        fn var(&self, id: u16) -> f32 {
            self.vars.get(id as usize).copied().unwrap_or(0.0)
        }
        fn varb(&self, id: u16) -> f32 {
            self.varbs.get(id as usize).copied().unwrap_or(0.0)
        }
        fn part_prop(&self, _: u16, _: PartProp) -> f32 {
            0.0
        }
    }

    fn eval_str(expr: &str, ctx: &TestCtx, syms: &mut SymbolTable) -> f32 {
        let compiled = compile(expr, syms).unwrap_or_else(|e| panic!("failed '{expr}': {e}"));
        let mut stack = Vec::new();
        compiled.eval(ctx, &mut stack)
    }

    #[test]
    fn expr_arithmetic_trig_and_functions() {
        let mut syms = SymbolTable::new();
        let ctx = TestCtx {
            time: 0.0,
            limb_swing: 1.0,
            limb_speed: 0.5,
            is_sprinting: true,
            vars: vec![2.0],
            varbs: vec![1.0],
        };
        let _ = syms.intern_var("var.speed");
        let _ = syms.intern_varb("varb.active");

        assert!((eval_str("1 + 2 * 3 - 4 / 2", &ctx, &mut syms) - 5.0).abs() < 1e-5);
        assert!((eval_str("abs(-3.5) + min(10, 2, 5) + max(-1, 4)", &ctx, &mut syms) - 9.5).abs() < 1e-5);
        assert!((eval_str("clamp(15, 0, 10)", &ctx, &mut syms) - 10.0).abs() < 1e-5);
        assert!((eval_str("lerp(0.25, 10, 20)", &ctx, &mut syms) - 12.5).abs() < 1e-5);
        assert!((eval_str("sin(pi / 2) + cos(0)", &ctx, &mut syms) - 2.0).abs() < 1e-5);
        assert!((eval_str("torad(180) - pi", &ctx, &mut syms)).abs() < 1e-5);
        assert!((eval_str("if(is_sprinting && varb.active, var.speed * 3, 0)", &ctx, &mut syms) - 6.0).abs() < 1e-5);
        assert!((eval_str("if(0, 10, 1, 20, 30)", &ctx, &mut syms) - 20.0).abs() < 1e-5);
        assert!((eval_str("between(5, 1, 10) + in(3, 1, 2, 3)", &ctx, &mut syms) - 2.0).abs() < 1e-5);
        assert_eq!(eval_str("nbt(SelectedItem.id, raw:iregex:.*shield.*)", &ctx, &mut syms), 0.0);
    }
}

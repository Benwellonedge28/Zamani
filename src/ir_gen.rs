//! Zamani legacy intermediate representation.
//!
//! The typed, SSA-like IR data model that the code-generation backends and
//! the classical compatibility adapter consume. Only the data model is kept:
//! the old AST-to-IR generator was written against AST and lexer modules
//! this crate no longer has, and lowering now goes through ZUIR and ZCIR.

// ─── IR Types ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum IrType {
    Void,
    Bool,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F32,
    F64,
    Ptr(Box<Self>),
    Array(Box<Self>, usize),
    Struct(String, Vec<(String, Self)>),
    Function(Vec<Self>, Box<Self>),
    Quantum,
    Opaque(String),
}

impl IrType {
    #[must_use]
    #[allow(
        clippy::match_same_arms,
        reason = "each arm names one case of the domain so the cases can be checked one by one"
    )]
    pub fn ir_name(&self) -> String {
        match self {
            Self::Void => "void".into(),
            Self::Bool => "i1".into(),
            Self::I8 => "i8".into(),
            Self::I16 => "i16".into(),
            Self::I32 => "i32".into(),
            Self::I64 => "i64".into(),
            Self::I128 => "i128".into(),
            Self::U8 => "i8".into(),
            Self::U16 => "i16".into(),
            Self::U32 => "i32".into(),
            Self::U64 => "i64".into(),
            Self::U128 => "i128".into(),
            Self::F32 => "float".into(),
            Self::F64 => "double".into(),
            Self::Ptr(inner) => format!("{}*", inner.ir_name()),
            Self::Array(inner, n) => format!("[{} x {}]", n, inner.ir_name()),
            Self::Struct(name, _) => format!("%struct.{name}"),
            Self::Function(params, ret) => {
                let ps: Vec<String> = params.iter().map(Self::ir_name).collect();
                format!("{} ({})", ret.ir_name(), ps.join(", "))
            }
            Self::Quantum => "i64".into(),
            Self::Opaque(n) => format!("%{n}"),
        }
    }
}

// ─── IR Values ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct IrRegister(pub String, pub IrType);

impl IrRegister {
    pub fn new(name: impl Into<String>, ty: IrType) -> Self {
        Self(name.into(), ty)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrValue {
    Reg(IrRegister),
    ConstInt(i64, IrType),
    ConstFloat(f64, IrType),
    ConstBool(bool),
    ConstStr(String),
    /// Address of a named global symbol (e.g. a string literal constant or
    /// a lifted lambda function). `len` is the byte length of the
    /// underlying `[len x i8]` global array (including any null
    /// terminator) when the global is a string constant; use 0 when the
    /// referenced global isn't an `[N x i8]` array (e.g. a function
    /// symbol), in which case the bare `@name` form is emitted instead of
    /// a `getelementptr`.
    GlobalPtr(String, usize),
    ConstNull,
    Void,
}

impl IrValue {
    #[must_use]
    #[allow(
        clippy::match_same_arms,
        reason = "each arm names one case of the domain so the cases can be checked one by one"
    )]
    pub fn ty(&self) -> IrType {
        match self {
            Self::Reg(r) => r.1.clone(),
            Self::ConstInt(_, t) => t.clone(),
            Self::ConstFloat(_, t) => t.clone(),
            Self::ConstBool(_) => IrType::Bool,
            Self::ConstStr(_) => IrType::Ptr(Box::new(IrType::I8)),
            Self::GlobalPtr(..) => IrType::Ptr(Box::new(IrType::I8)),
            Self::ConstNull => IrType::Ptr(Box::new(IrType::Void)),
            Self::Void => IrType::Void,
        }
    }

    #[must_use]
    pub fn to_ir_string(&self) -> String {
        match self {
            Self::Reg(r) => format!("%{}", r.0),
            Self::ConstInt(n, _) => n.to_string(),
            Self::ConstFloat(f, _) => format!("{f:.6e}"),
            Self::ConstBool(b) => {
                if *b {
                    "true".into()
                } else {
                    "false".into()
                }
            }
            Self::ConstStr(s) => format!("c\"{s}\\00\""),
            Self::GlobalPtr(name, len) => {
                if *len > 0 {
                    format!(
                        "getelementptr inbounds ([{len} x i8], [{len} x i8]* @{name}, i64 0, i64 0)"
                    )
                } else {
                    format!("@{name}")
                }
            }
            Self::ConstNull => "null".into(),
            Self::Void => "void".into(),
        }
    }
}

// ─── IR Instructions ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum IrInstruction {
    // Stack-based allocation
    Alloca(IrRegister, IrType),
    Load(IrRegister, IrValue),
    Store(IrValue, IrValue),
    // Arithmetic
    Add(IrRegister, IrValue, IrValue),
    Sub(IrRegister, IrValue, IrValue),
    Mul(IrRegister, IrValue, IrValue),
    Div(IrRegister, IrValue, IrValue),
    Rem(IrRegister, IrValue, IrValue),
    Neg(IrRegister, IrValue),
    // Bitwise
    And(IrRegister, IrValue, IrValue),
    Or(IrRegister, IrValue, IrValue),
    Xor(IrRegister, IrValue, IrValue),
    Shl(IrRegister, IrValue, IrValue),
    Shr(IrRegister, IrValue, IrValue),
    Not(IrRegister, IrValue),
    // Comparison
    Cmp(IrRegister, CmpOp, IrValue, IrValue),
    // Control flow
    Label(String),
    Jump(String),
    CondJump(IrValue, String, String),
    Ret(Option<IrValue>),
    Unreachable,
    // Calls
    Call(Option<IrRegister>, String, Vec<IrValue>),
    CallIndirect(Option<IrRegister>, IrValue, Vec<IrValue>),
    // Memory
    GetElementPtr(IrRegister, IrValue, Vec<IrValue>),
    BitCast(IrRegister, IrValue, IrType),
    // Assignments
    Assign(IrRegister, IrValue),
    // Phi (SSA)
    Phi(IrRegister, Vec<(IrValue, String)>),
    // Conversions
    ZExt(IrRegister, IrValue, IrType),
    SExt(IrRegister, IrValue, IrType),
    Trunc(IrRegister, IrValue, IrType),
    FpExt(IrRegister, IrValue, IrType),
    FpTrunc(IrRegister, IrValue, IrType),
    SIToFP(IrRegister, IrValue, IrType),
    FPToSI(IrRegister, IrValue, IrType),
    // Zamani-specific
    QuantumGate(IrRegister, String, Vec<IrValue>),
    NanoOp(IrRegister, String, Vec<IrValue>),
    SankofaRecall(IrRegister, IrValue),
    SankofaRemember(String, IrValue),
    // Comments (preserved for readability)
    Comment(String),
}

impl IrInstruction {
    #[must_use]
    #[allow(
        clippy::too_many_lines,
        reason = "one sequential algorithm; splitting it would scatter the steps"
    )]
    #[allow(
        clippy::option_if_let_else,
        reason = "the branches read more clearly as an if let"
    )]
    pub fn to_ir_string(&self) -> String {
        match self {
            Self::Alloca(r, ty) => format!("  %{} = alloca {}", r.0, ty.ir_name()),
            Self::Load(r, ptr) => format!(
                "  %{} = load {}, {}* {}",
                r.0,
                r.1.ir_name(),
                r.1.ir_name(),
                ptr.to_ir_string()
            ),
            Self::Store(val, ptr) => format!(
                "  store {} {}, {}* {}",
                val.ty().ir_name(),
                val.to_ir_string(),
                val.ty().ir_name(),
                ptr.to_ir_string()
            ),
            Self::Add(r, a, b) => format!(
                "  %{} = add {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Sub(r, a, b) => format!(
                "  %{} = sub {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Mul(r, a, b) => format!(
                "  %{} = mul {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Div(r, a, b) => format!(
                "  %{} = sdiv {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Rem(r, a, b) => format!(
                "  %{} = srem {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Neg(r, a) => format!(
                "  %{} = sub {} 0, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string()
            ),
            Self::And(r, a, b) => format!(
                "  %{} = and {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Or(r, a, b) => format!(
                "  %{} = or {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Xor(r, a, b) => format!(
                "  %{} = xor {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Shl(r, a, b) => format!(
                "  %{} = shl {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Shr(r, a, b) => format!(
                "  %{} = ashr {} {}, {}",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string(),
                b.to_ir_string()
            ),
            Self::Not(r, a) => format!(
                "  %{} = xor {} {}, -1",
                r.0,
                a.ty().ir_name(),
                a.to_ir_string()
            ),
            Self::Cmp(r, op, a, b) => {
                let pred = match op {
                    CmpOp::Eq => "eq",
                    CmpOp::Ne => "ne",
                    CmpOp::Lt => "slt",
                    CmpOp::Le => "sle",
                    CmpOp::Gt => "sgt",
                    CmpOp::Ge => "sge",
                    CmpOp::FLt => "olt",
                    CmpOp::FLe => "ole",
                    CmpOp::FGt => "ogt",
                    CmpOp::FGe => "oge",
                    CmpOp::FEq => "oeq",
                    CmpOp::FNe => "one",
                };
                let instr = if a.ty() == IrType::F64 || a.ty() == IrType::F32 {
                    "fcmp"
                } else {
                    "icmp"
                };
                format!(
                    "  %{} = {} {} {} {}, {}",
                    r.0,
                    instr,
                    pred,
                    a.ty().ir_name(),
                    a.to_ir_string(),
                    b.to_ir_string()
                )
            }
            Self::Label(l) => format!("{l}:"),
            Self::Jump(l) => format!("  br label %{l}"),
            Self::CondJump(cond, t, f) => format!(
                "  br i1 {}, label %{}, label %{}",
                cond.to_ir_string(),
                t,
                f
            ),
            Self::Ret(None) => "  ret void".into(),
            Self::Ret(Some(v)) => {
                format!("  ret {} {}", v.ty().ir_name(), v.to_ir_string())
            }
            Self::Unreachable => "  unreachable".into(),
            Self::Call(reg, func, args) => {
                let args_str: Vec<String> = args
                    .iter()
                    .map(|a| format!("{} {}", a.ty().ir_name(), a.to_ir_string()))
                    .collect();
                match reg {
                    Some(r) => format!(
                        "  %{} = call {} @{}({})",
                        r.0,
                        r.1.ir_name(),
                        func,
                        args_str.join(", ")
                    ),
                    None => format!("  call void @{}({})", func, args_str.join(", ")),
                }
            }
            Self::Assign(r, v) => format!("  %{} = {}", r.0, v.to_ir_string()),
            Self::Phi(r, incoming) => {
                let pairs: Vec<String> = incoming
                    .iter()
                    .map(|(v, l)| format!("[{}, %{}]", v.to_ir_string(), l))
                    .collect();
                format!("  %{} = phi {} {}", r.0, r.1.ir_name(), pairs.join(", "))
            }
            Self::ZExt(r, v, t) => format!(
                "  %{} = zext {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::SExt(r, v, t) => format!(
                "  %{} = sext {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::Trunc(r, v, t) => format!(
                "  %{} = trunc {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::SIToFP(r, v, t) => format!(
                "  %{} = sitofp {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::FPToSI(r, v, t) => format!(
                "  %{} = fptosi {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::BitCast(r, v, t) => format!(
                "  %{} = bitcast {} {} to {}",
                r.0,
                v.ty().ir_name(),
                v.to_ir_string(),
                t.ir_name()
            ),
            Self::GetElementPtr(r, base, indices) => {
                let idx_str: Vec<String> = indices
                    .iter()
                    .map(|i| format!("{} {}", i.ty().ir_name(), i.to_ir_string()))
                    .collect();
                format!(
                    "  %{} = getelementptr {}, {}* {}, {}",
                    r.0,
                    base.ty().ir_name(),
                    base.ty().ir_name(),
                    base.to_ir_string(),
                    idx_str.join(", ")
                )
            }
            Self::QuantumGate(r, gate, args) => {
                let args_str = args
                    .iter()
                    .map(|a| format!("{} {}", a.ty().ir_name(), a.to_ir_string()))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "  %{} = call i64 @__quantum_rt_{}({})",
                    r.0,
                    gate.to_lowercase(),
                    args_str
                )
            }
            Self::NanoOp(r, op, args) => {
                format!(
                    "  ; nano_op {} {} [{}]",
                    op,
                    r.0,
                    args.iter()
                        .map(IrValue::to_ir_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Self::SankofaRecall(r, domain) => {
                format!("  ; sankofa_recall {} from {}", r.0, domain.to_ir_string())
            }
            Self::SankofaRemember(name, val) => {
                format!("  ; sankofa_remember {} = {}", name, val.to_ir_string())
            }
            Self::Comment(c) => format!("  ; {c}"),
            _ => "  ; <unimplemented ir instruction>".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    FEq,
    FNe,
    FLt,
    FLe,
    FGt,
    FGe,
}

// ─── IR Function ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct IrFunction {
    pub name: String,
    pub params: Vec<(String, IrType)>,
    pub return_type: IrType,
    pub body: Vec<IrInstruction>,
    pub is_external: bool,
}

impl IrFunction {
    pub fn new(
        name: impl Into<String>,
        params: Vec<(String, IrType)>,
        return_type: IrType,
    ) -> Self {
        Self {
            name: name.into(),
            params,
            return_type,
            body: vec![],
            is_external: false,
        }
    }

    pub fn push(&mut self, ins: IrInstruction) {
        self.body.push(ins);
    }

    #[must_use]
    pub fn to_ir_string(&self) -> String {
        if self.is_external {
            let params: Vec<String> = self.params.iter().map(|(_, t)| t.ir_name()).collect();
            return format!(
                "declare {} @{}({})",
                self.return_type.ir_name(),
                self.name,
                params.join(", ")
            );
        }
        let params: Vec<String> = self
            .params
            .iter()
            .map(|(n, t)| format!("{} %{}", t.ir_name(), n))
            .collect();
        let mut out = format!(
            "define {} @{}({}) {{\n",
            self.return_type.ir_name(),
            self.name,
            params.join(", ")
        );
        for inst in &self.body {
            out.push_str(&inst.to_ir_string());
            out.push('\n');
        }
        out.push_str("}\n");
        out
    }
}

// ─── IR Module ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct IrGlobal {
    pub name: String,
    pub ty: IrType,
    pub value: IrValue,
    pub is_const: bool,
}

#[derive(Debug, Clone)]
pub struct IrModule {
    pub name: String,
    pub functions: Vec<IrFunction>,
    pub globals: Vec<IrGlobal>,
    pub type_defs: Vec<(String, Vec<(String, IrType)>)>,
    pub string_literals: Vec<(String, String)>,
    pub target_triple: String,
    pub data_layout: String,
}

impl IrModule {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            functions: vec![],
            globals: vec![],
            type_defs: vec![],
            string_literals: vec![],
            target_triple: "x86_64-pc-linux-gnu".into(),
            data_layout: "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
                .into(),
        }
    }

    pub fn add_function(&mut self, f: IrFunction) {
        self.functions.push(f);
    }

    pub fn add_global(&mut self, g: IrGlobal) {
        self.globals.push(g);
    }

    /// Total number of IR instructions across all functions in this module.
    #[must_use]
    pub fn instruction_count(&self) -> usize {
        self.functions.iter().map(|f| f.body.len()).sum()
    }

    #[must_use]
    pub fn to_ir_string(&self) -> String {
        use std::fmt::Write as _;

        let mut out = String::new();
        let _ = writeln!(out, "; Zamani LLVM IR — module: {}", self.name);
        let _ = writeln!(out, "target triple = \"{}\"", self.target_triple);
        let _ = write!(out, "target datalayout = \"{}\"\n\n", self.data_layout);

        // String constants
        for (name, s) in &self.string_literals {
            let _ = writeln!(
                out,
                "@{} = private unnamed_addr constant [{} x i8] c\"{}\\00\"",
                name,
                s.len() + 1,
                s
            );
        }
        if !self.string_literals.is_empty() {
            out.push('\n');
        }

        // Globals
        for g in &self.globals {
            let kw = if g.is_const { "constant" } else { "global" };
            let _ = writeln!(
                out,
                "@{} = {} {} {}",
                g.name,
                kw,
                g.ty.ir_name(),
                g.value.to_ir_string()
            );
        }
        if !self.globals.is_empty() {
            out.push('\n');
        }

        // Functions
        for f in &self.functions {
            out.push_str(&f.to_ir_string());
            out.push('\n');
        }
        out
    }
}

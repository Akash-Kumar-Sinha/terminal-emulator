use std::ops::Deref;

use vte::Params;

// INFO: Stack-allocated parameter buffer avoiding heap allocations for common CSI sequences.
pub enum FlatParams {
    Stack { buf: [u16; 16], len: usize },
    Heap(Vec<u16>),
}

impl Deref for FlatParams {
    type Target = [u16];

    fn deref(&self) -> &[u16] {
        match self {
            Self::Stack { buf, len } => &buf[..*len],
            Self::Heap(vec) => vec.as_slice(),
        }
    }
}

pub fn flatten_params_stack(params: &Params) -> FlatParams {
    let mut buf = [0u16; 16];
    let mut len = 0usize;
    let mut spilled: Option<Vec<u16>> = None;

    for group in params.iter() {
        if group.is_empty() {
            if let Some(vec) = &mut spilled {
                vec.push(0);
            } else if len < 16 {
                buf[len] = 0;
                len += 1;
            } else {
                let mut vec = Vec::with_capacity(24);
                vec.extend_from_slice(&buf[..len]);
                vec.push(0);
                spilled = Some(vec);
            }
        } else if let Some(vec) = &mut spilled {
            vec.extend_from_slice(group);
        } else if len + group.len() <= 16 {
            buf[len..len + group.len()].copy_from_slice(group);
            len += group.len();
        } else {
            let mut vec = Vec::with_capacity(len + group.len() + 8);
            vec.extend_from_slice(&buf[..len]);
            vec.extend_from_slice(group);
            spilled = Some(vec);
        }
    }

    match spilled {
        Some(vec) => FlatParams::Heap(vec),
        None => FlatParams::Stack { buf, len },
    }
}

// INFO: Utility functions for unpacking and indexing ANSI CSI escape parameter sequences.
pub fn flatten_params(params: &Params) -> Vec<u16> {
    let mut out = Vec::new();
    for group in params.iter() {
        if group.is_empty() {
            out.push(0);
        } else {
            out.extend_from_slice(group);
        }
    }
    out
}

pub fn first_param(params: &Params, default: u16) -> u16 {
    match params.iter().next() {
        Some(g) if !g.is_empty() && g[0] != 0 => g[0],
        _ => default,
    }
}

pub fn nth_param(params: &Params, n: usize, default: u16) -> u16 {
    match params.iter().nth(n) {
        Some(g) if !g.is_empty() && g[0] != 0 => g[0],
        _ => default,
    }
}

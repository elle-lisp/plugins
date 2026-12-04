//! One primitive call: its arguments read and checked, its errors raised.
//!
//! Every check a backend relies on happens here, at the boundary. A
//! primitive's body reads each argument through `Call`, and `?` returns the
//! error the first bad argument raises.

use std::fmt::Display;

use elle_plugin::{ElleCtx, ElleResult, ElleValue};

use crate::api;
use crate::backend::{Failed, ParamSet, Rejected};

/// What a primitive's body answers: its value, or the error to raise.
pub type Answer<T = ElleValue> = Result<T, ElleResult>;

pub struct Call {
    ctx: *mut ElleCtx,
    args: *const ElleValue,
    nargs: usize,
    name: &'static str,
}

impl Call {
    /// Run a primitive's body over its arguments, and answer its value or
    /// raise its error.
    pub fn run(
        ctx: *mut ElleCtx,
        args: *const ElleValue,
        nargs: usize,
        name: &'static str,
        body: impl FnOnce(&Call) -> Answer,
    ) -> ElleResult {
        let call = Call { ctx, args, nargs, name };
        match body(&call) {
            Ok(v) => api().ok(v),
            Err(e) => e,
        }
    }

    fn arg(&self, i: usize) -> ElleValue {
        // SAFETY: the host hands `nargs` values at `args`, and checks the
        // arity each primitive declares before the call.
        unsafe { api().arg(self.args, self.nargs, i) }
    }

    /// An error of `kind`, its message prefixed with the primitive's name.
    pub fn error(&self, kind: &str, msg: impl Display) -> ElleResult {
        api().err(self.ctx, kind, &format!("{}: {}", self.name, msg))
    }

    /// A library failure, which the caller did not cause.
    pub fn failed(&self, _: Failed) -> ElleResult {
        self.error("crypto-error", "the crypto library failed")
    }

    /// A key that fails its standard's check.
    pub fn rejected(&self, _: Rejected, key: &str) -> ElleResult {
        self.error("value-error", format!("{} fails its standard's check", key))
    }

    /// Argument `i` as bytes: a string's UTF-8, or bytes as they are.
    pub fn bytes(&self, i: usize, pos: &str) -> Answer<Vec<u8>> {
        let a = api();
        let v = self.arg(i);
        if let Some(s) = a.get_string(v) {
            Ok(s.as_bytes().to_vec())
        } else if let Some(b) = a.get_bytes(v) {
            Ok(b.to_vec())
        } else {
            Err(self.error("type-error", format!("{} must be string or bytes", pos)))
        }
    }

    /// Argument `i` as exactly `len` bytes. A wrong length is a range-error,
    /// so a truncated key never silently derives a different identity.
    pub fn sized(&self, i: usize, pos: &str, len: usize) -> Answer<Vec<u8>> {
        let data = self.bytes(i, pos)?;
        if data.len() != len {
            return Err(self.error(
                "range-error",
                format!("{} must be exactly {} bytes, got {}", pos, len, data.len()),
            ));
        }
        Ok(data)
    }

    /// Argument `i` as exactly `N` bytes, in an array.
    pub fn array<const N: usize>(&self, i: usize, pos: &str) -> Answer<[u8; N]> {
        let data = self.sized(i, pos, N)?;
        Ok(<[u8; N]>::try_from(data.as_slice()).expect("sized checked the length"))
    }

    /// Argument `i` as an integer from 0 to `max`.
    pub fn length(&self, i: usize, max: usize) -> Answer<usize> {
        let n = api()
            .get_int(self.arg(i))
            .ok_or_else(|| self.error("type-error", "length must be an integer"))?;
        usize::try_from(n)
            .ok()
            .filter(|&n| n <= max)
            .ok_or_else(|| self.error("range-error", format!("length must be from 0 to {}, got {}", max, n)))
    }

    /// Argument `i` as the parameter set its keyword names.
    pub fn set<S: ParamSet>(&self, i: usize) -> Answer<S> {
        let a = api();
        let v = self.arg(i);
        if !a.check_keyword(v) {
            return Err(self.error("type-error", format!("set must be a keyword, got {}", a.type_name(v))));
        }
        let name = a.get_keyword_name(self.ctx, v).unwrap_or("");
        S::named(name).ok_or_else(|| {
            let names: Vec<String> = S::ALL.iter().map(|s| format!(":{}", s.name())).collect();
            self.error("value-error", format!("set must be one of {}, got :{}", names.join(", "), name))
        })
    }

    pub fn out_bytes(&self, b: &[u8]) -> ElleValue {
        api().bytes(self.ctx, b)
    }

    pub fn out_bool(&self, b: bool) -> ElleValue {
        api().boolean(b)
    }

    pub fn out_nil(&self) -> ElleValue {
        api().nil()
    }

    pub fn out_struct(&self, fields: &[(&str, ElleValue)]) -> ElleValue {
        api().build_struct(self.ctx, fields)
    }
}

/// Define `$fn` as the extern function of the primitive `$name`, whose body
/// reads its arguments through the `Call` bound to `$c`.
macro_rules! primitive {
    ($fn:ident, $name:expr, |$c:ident| $body:expr) => {
        extern "C" fn $fn(
            ctx: *mut elle_plugin::ElleCtx,
            args: *const elle_plugin::ElleValue,
            nargs: usize,
        ) -> elle_plugin::ElleResult {
            $crate::call::Call::run(ctx, args, nargs, $name, |$c| $body)
        }
    };
}

//! `mujoco::`: MuJoCo through its native C API (build with `--features mujoco`).
//!
//! The Rust side talks to `native/mujoco/tulpa_mj.c`, a shim compiled against the installed
//! MuJoCo headers, so no struct layouts are hard-coded here. One `MjSim` owns a model and N
//! environments (independent `mjData`), which `step_all` advances on parallel threads.
//!
//! `MjSim` answers the same methods as `cosim::`'s `CoSim` (`info reset observe step set_ctrl
//! set_state apply_force close`), so a controller written against one runs on the other. The
//! typed, unit-aware API on top of both is `std/mujoco`.
//!
//! Without the feature the module still exists: `mujoco::available()` is `false` and
//! `mujoco::load` explains how to enable it (or to use `cosim::` against .RAV IDE instead).

use crate::value::{Dict, NativeFn, Value};

type Res = Result<Value, String>;

pub const NAMES: &[&str] = &["available", "version", "load", "backends"];

#[cfg(feature = "mujoco")]
pub use imp::{cosim_v2_raw, CAPABILITIES, PROTOCOL2};

pub fn path(name: &str) -> Option<Value> {
    FNS.iter()
        .find(|(n, _)| *n == name)
        .map(|(n, f)| Value::Builtin(n, *f))
}

const FNS: &[(&str, NativeFn)] = &[
    ("available", |_, _| {
        Ok(Value::Bool(cfg!(feature = "mujoco")))
    }),
    ("version", |_, _| {
        Ok(imp::version().map(Value::str).unwrap_or(Value::Nil))
    }),
    ("backends", |_, _| {
        let mut v = vec![Value::str("cosim")];
        if cfg!(feature = "mujoco") {
            v.insert(0, Value::str("native"));
        }
        Ok(Value::list(v))
    }),
    ("load", |i, a: Vec<Value>| {
        let mut path = match a.first() {
            Some(Value::Str(s)) => s.to_string(),
            _ => return Err("mujoco::load(path, envs=1): path must be a string".into()),
        };
        // relative paths: the working directory first, then the running program's directory
        if !std::path::Path::new(&path).exists() {
            if let Some(dir) = i.base_dirs.first() {
                let alt = dir.join(&path);
                if alt.exists() {
                    path = alt.display().to_string();
                }
            }
        }
        let envs = match a.get(1) {
            None | Some(Value::Nil) => 1,
            Some(v) => {
                v.as_i64()
                    .filter(|n| (1..=4096).contains(n))
                    .ok_or("mujoco::load: envs must be an int in 1..4096")? as i32
            }
        };
        imp::load(&path, envs)
    }),
];

// ---------------------------------------------------------------------------- shared helpers

#[cfg_attr(not(feature = "mujoco"), allow(dead_code))]
fn num(v: &Value, what: &str) -> Result<f64, String> {
    match v {
        Value::Quantity(q) => Ok(q.si),
        _ => v
            .as_f64()
            .ok_or_else(|| format!("{what}: expected a number, got {}", v.type_name())),
    }
}

#[cfg_attr(not(feature = "mujoco"), allow(dead_code))]
fn floats(v: &Value, what: &str) -> Result<Vec<f64>, String> {
    match v {
        Value::List(l) => l.borrow().iter().map(|x| num(x, what)).collect(),
        _ => Err(format!(
            "{what}: expected a list of numbers, got {}",
            v.type_name()
        )),
    }
}

#[cfg_attr(not(feature = "mujoco"), allow(dead_code))]
fn flist(xs: &[f64]) -> Value {
    Value::list(xs.iter().map(|x| Value::Float(*x)).collect())
}

#[cfg_attr(not(feature = "mujoco"), allow(dead_code))]
fn rows(xs: &[f64], ncol: usize) -> Value {
    if ncol == 0 {
        return Value::list(vec![]);
    }
    Value::list(xs.chunks(ncol).map(flist).collect())
}

#[cfg_attr(not(feature = "mujoco"), allow(dead_code))]
fn dict(pairs: Vec<(&str, Value)>) -> Value {
    let mut d = Dict::default();
    for (k, v) in pairs {
        let _ = d.set(Value::str(k), v);
    }
    Value::dict(d)
}

#[cfg(not(feature = "mujoco"))]
mod imp {
    use super::*;
    pub fn version() -> Option<String> {
        None
    }
    pub fn load(_: &str, _: i32) -> Res {
        Err(
            "mujoco::load: this Tulpa was built without native MuJoCo. Rebuild with \
             `cargo build --release --features mujoco` (needs MuJoCo: `pip install mujoco` or \
             MUJOCO_DIR), or use the co-simulation backend: `cosim::connect()` from .RAV IDE, \
             or `mj.open(path, backend: \"cosim\")` in std/mujoco"
                .into(),
        )
    }
}

#[cfg(feature = "mujoco")]
mod imp {
    use super::*;
    use crate::value::Native;
    use std::ffi::{c_char, c_int, CStr, CString};

    #[repr(C)]
    pub struct Handle {
        _p: [u8; 0],
    }

    extern "C" {
        fn tmj_version() -> *const c_char;
        fn tmj_load(
            path: *const c_char,
            nenv: c_int,
            err: *mut c_char,
            errlen: c_int,
        ) -> *mut Handle;
        fn tmj_free(h: *mut Handle);
        fn tmj_wrap(m: *mut std::ffi::c_void, d: *mut std::ffi::c_void) -> *mut Handle;
        fn tmj_save_xml(
            h: *mut Handle,
            path: *const c_char,
            err: *mut c_char,
            errlen: c_int,
        ) -> c_int;
        fn tmj_dims(h: *const Handle, out: *mut c_int);
        fn tmj_name(h: *const Handle, kind: c_int, id: c_int) -> *const c_char;
        fn tmj_id(h: *const Handle, kind: c_int, name: *const c_char) -> c_int;
        fn tmj_nopt() -> c_int;
        fn tmj_get_opt(h: *const Handle, o: *mut f64);
        fn tmj_set_opt(h: *mut Handle, o: *const f64);
        fn tmj_reset(h: *mut Handle, e: c_int, key: c_int) -> c_int;
        fn tmj_step(h: *mut Handle, e: c_int, n: c_int) -> c_int;
        fn tmj_forward(h: *mut Handle, e: c_int) -> c_int;
        fn tmj_inverse(h: *mut Handle, e: c_int) -> c_int;
        fn tmj_time(h: *const Handle, e: c_int) -> f64;
        fn tmj_warnings(h: *const Handle, e: c_int) -> c_int;
        fn tmj_state_size(h: *const Handle) -> c_int;
        fn tmj_get_state(h: *const Handle, e: c_int, out: *mut f64) -> c_int;
        fn tmj_set_state(h: *mut Handle, e: c_int, inp: *const f64) -> c_int;
        fn tmj_copy_env(h: *mut Handle, dst: c_int, src: c_int) -> c_int;
        fn tmj_field(h: *mut Handle, e: c_int, name: *const c_char, len: *mut c_int) -> *mut f64;
        fn tmj_ifield(h: *const Handle, name: *const c_char, out: *mut c_int, cap: c_int) -> c_int;
        fn tmj_geom_rgba(h: *const Handle, out: *mut f64) -> c_int;
        fn tmj_jac(
            h: *const Handle,
            e: c_int,
            kind: c_int,
            id: c_int,
            jacp: *mut f64,
            jacr: *mut f64,
        ) -> c_int;
        fn tmj_full_m(h: *const Handle, e: c_int, out: *mut f64) -> c_int;
        fn tmj_ncon(h: *const Handle, e: c_int) -> c_int;
        fn tmj_contact(h: *const Handle, e: c_int, i: c_int, out: *mut f64) -> c_int;
        fn tmj_set_const(h: *mut Handle) -> c_int;
    }

    pub fn version() -> Option<String> {
        // SAFETY: returns a static NUL-terminated string.
        Some(
            unsafe { CStr::from_ptr(tmj_version()) }
                .to_string_lossy()
                .into_owned(),
        )
    }

    /// Object kinds, as numbered by the shim.
    #[derive(Clone, Copy)]
    enum Kind {
        Body = 0,
        Joint = 1,
        Geom = 2,
        Site = 3,
        Actuator = 4,
        Sensor = 5,
        Key = 6,
        Camera = 7,
    }

    fn kind_of(s: &str) -> Result<Kind, String> {
        Ok(match s {
            "body" => Kind::Body,
            "joint" => Kind::Joint,
            "geom" => Kind::Geom,
            "site" => Kind::Site,
            "actuator" => Kind::Actuator,
            "sensor" => Kind::Sensor,
            "key" | "keyframe" => Kind::Key,
            "camera" => Kind::Camera,
            _ => return Err(format!("mujoco: unknown object kind '{s}' (body, joint, geom, site, actuator, sensor, key, camera)")),
        })
    }

    #[derive(Clone, Copy, Default)]
    struct Dims {
        nq: usize,
        nv: usize,
        nu: usize,
        na: usize,
        nbody: usize,
        njnt: usize,
        ngeom: usize,
        nsite: usize,
        nsensor: usize,
        nsensordata: usize,
        nkey: usize,
        ncam: usize,
        nmocap: usize,
        nenv: usize,
    }

    /// Owner of the C handle. `Send` so environments can be stepped on worker threads; the shim
    /// guarantees that distinct environment indices touch distinct `mjData`.
    struct Ptr(*mut Handle);
    unsafe impl Send for Ptr {}
    unsafe impl Sync for Ptr {}

    pub struct MjSim {
        h: Ptr,
        path: String,
        dims: Dims,
        closed: bool,
    }

    impl Drop for MjSim {
        fn drop(&mut self) {
            if !self.h.0.is_null() {
                // SAFETY: handle came from tmj_load and is freed once.
                unsafe { tmj_free(self.h.0) };
                self.h.0 = std::ptr::null_mut();
            }
        }
    }

    fn cstr(s: &str) -> Result<CString, String> {
        CString::new(s).map_err(|_| "mujoco: string contains a NUL byte".to_string())
    }

    pub fn load(path: &str, envs: i32) -> Res {
        if !std::path::Path::new(path).exists() {
            return Err(format!("mujoco::load: no such model file '{path}'"));
        }
        let p = cstr(path)?;
        let mut err = vec![0 as c_char; 1024];
        // SAFETY: valid C string and buffer.
        let h = unsafe { tmj_load(p.as_ptr(), envs, err.as_mut_ptr(), err.len() as c_int) };
        let msg = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        if h.is_null() {
            return Err(format!("mujoco::load: {path}: {msg}"));
        }
        let mut d = [0 as c_int; 14];
        unsafe { tmj_dims(h, d.as_mut_ptr()) };
        let u = |i: usize| d[i].max(0) as usize;
        let dims = Dims {
            nq: u(0),
            nv: u(1),
            nu: u(2),
            na: u(3),
            nbody: u(4),
            njnt: u(5),
            ngeom: u(6),
            nsite: u(7),
            nsensor: u(8),
            nsensordata: u(9),
            nkey: u(10),
            ncam: u(11),
            nmocap: u(12),
            nenv: u(13),
        };
        Ok(Value::native(MjSim {
            h: Ptr(h),
            path: path.to_string(),
            dims,
            closed: false,
        }))
    }

    const JOINT_TYPES: [&str; 4] = ["free", "ball", "slide", "hinge"];

    impl MjSim {
        fn h(&self) -> Result<*mut Handle, String> {
            if self.closed {
                Err("mujoco: simulation is closed".into())
            } else {
                Ok(self.h.0)
            }
        }

        fn env_arg(&self, v: Option<&Value>) -> Result<i32, String> {
            match v {
                None | Some(Value::Nil) => Ok(0),
                Some(v) => {
                    let e = v.as_i64().ok_or("mujoco: env index must be an int")?;
                    if e < 0 || e as usize >= self.dims.nenv {
                        Err(format!(
                            "mujoco: env {e} out of range (0..{})",
                            self.dims.nenv
                        ))
                    } else {
                        Ok(e as i32)
                    }
                }
            }
        }

        /// Reset target: nil → first keyframe if the model has one (as the co-simulator does),
        /// -1 → the model's defaults (qpos0), else a keyframe name or index.
        fn key_arg(&self, v: Option<&Value>) -> Result<c_int, String> {
            match v {
                None | Some(Value::Nil) => Ok(if self.dims.nkey > 0 { 0 } else { -1 }),
                Some(Value::Int(-1)) => Ok(-1),
                v => Ok(self.obj(Kind::Key, v, self.dims.nkey, "reset(key)")? as c_int),
            }
        }

        fn name(&self, k: Kind, id: usize) -> Value {
            // SAFETY: id in range by construction; the pointer is owned by the model.
            let p = unsafe { tmj_name(self.h.0, k as c_int, id as c_int) };
            if p.is_null() {
                Value::Nil
            } else {
                Value::str(unsafe { CStr::from_ptr(p) }.to_string_lossy().as_ref())
            }
        }

        fn names(&self, k: Kind, n: usize) -> Vec<Value> {
            (0..n).map(|i| self.name(k, i)).collect()
        }

        /// Accepts an id or a name for an object of kind `k`.
        fn obj(&self, k: Kind, v: Option<&Value>, n: usize, what: &str) -> Result<usize, String> {
            let id = match v {
                Some(Value::Str(s)) => {
                    let c = cstr(s)?;
                    let id = unsafe { tmj_id(self.h.0, k as c_int, c.as_ptr()) };
                    if id < 0 {
                        return Err(format!("{what}: no object named '{s}'"));
                    }
                    id as usize
                }
                Some(v) => v
                    .as_i64()
                    .filter(|i| *i >= 0)
                    .ok_or(format!("{what}: expected a name or id"))?
                    as usize,
                None => return Err(format!("{what}: missing name or id")),
            };
            if id >= n {
                return Err(format!("{what}: id {id} out of range (0..{n})"));
            }
            Ok(id)
        }

        fn field_ptr(&self, name: &str, e: i32) -> Result<(*mut f64, usize), String> {
            let h = self.h()?;
            let c = cstr(name)?;
            let mut len: c_int = 0;
            let p = unsafe { tmj_field(h, e, c.as_ptr(), &mut len) };
            if p.is_null() {
                return Err(format!("mujoco: unknown field '{name}'"));
            }
            Ok((p, len.max(0) as usize))
        }

        fn field(&self, name: &str, e: i32) -> Result<&[f64], String> {
            let (p, n) = self.field_ptr(name, e)?;
            if n == 0 {
                return Ok(&[]);
            }
            // SAFETY: the shim returns `n` live mjtNum owned by the model/data, which outlive
            // this borrow of `self` (they are freed only in Drop).
            Ok(unsafe { std::slice::from_raw_parts(p, n) })
        }

        fn field_mut(&mut self, name: &str, e: i32) -> Result<&mut [f64], String> {
            let (p, n) = self.field_ptr(name, e)?;
            if n == 0 {
                return Ok(&mut []);
            }
            // SAFETY: as in `field`; `&mut self` makes this the only live view.
            Ok(unsafe { std::slice::from_raw_parts_mut(p, n) })
        }

        fn ifield(&self, name: &str) -> Result<Vec<i32>, String> {
            let c = cstr(name)?;
            let n = unsafe { tmj_ifield(self.h.0, c.as_ptr(), std::ptr::null_mut(), 0) };
            if n < 0 {
                return Err(format!("mujoco: unknown integer field '{name}'"));
            }
            let mut v = vec![0 as c_int; n as usize];
            unsafe { tmj_ifield(self.h.0, c.as_ptr(), v.as_mut_ptr(), n) };
            Ok(v)
        }

        fn set_floats(&mut self, name: &str, vals: &[f64], e: i32) -> Result<(), String> {
            let f = self.field_mut(name, e)?;
            if vals.len() != f.len() {
                return Err(format!(
                    "mujoco: field '{name}' has {} values, got {}",
                    f.len(),
                    vals.len()
                ));
            }
            if vals.iter().any(|x| !x.is_finite()) {
                return Err(format!("mujoco: field '{name}': values must be finite"));
            }
            f.copy_from_slice(vals);
            Ok(())
        }

        fn set_ctrl(&mut self, v: &Value, e: i32) -> Result<(), String> {
            let c = floats(v, "ctrl")?;
            self.set_floats("ctrl", &c, e)
        }

        fn options(&self) -> Vec<f64> {
            let n = unsafe { tmj_nopt() } as usize;
            let mut o = vec![0.0; n];
            unsafe { tmj_get_opt(self.h.0, o.as_mut_ptr()) };
            o
        }

        fn joints(&self) -> Result<Value, String> {
            let t = self.ifield("jnt_type")?;
            let qa = self.ifield("jnt_qposadr")?;
            let da = self.ifield("jnt_dofadr")?;
            let body = self.ifield("jnt_bodyid")?;
            let lim = self.ifield("jnt_limited")?;
            let range = self.field("jnt_range", 0)?.to_vec();
            Ok(Value::list(
                (0..self.dims.njnt)
                    .map(|j| {
                        dict(vec![
                            ("id", Value::Int(j as i64)),
                            ("name", self.name(Kind::Joint, j)),
                            (
                                "type",
                                Value::str(JOINT_TYPES.get(t[j] as usize).copied().unwrap_or("?")),
                            ),
                            ("qposadr", Value::Int(qa[j] as i64)),
                            ("dofadr", Value::Int(da[j] as i64)),
                            ("body", self.name(Kind::Body, body[j].max(0) as usize)),
                            ("limited", Value::Bool(lim[j] != 0)),
                            ("range", flist(&range[2 * j..2 * j + 2])),
                        ])
                    })
                    .collect(),
            ))
        }

        fn actuators(&self) -> Result<Value, String> {
            let trn = self.ifield("actuator_trnid")?;
            let ttype = self.ifield("actuator_trntype")?;
            let lim = self.ifield("actuator_ctrllimited")?;
            let range = self.field("actuator_ctrlrange", 0)?.to_vec();
            let gear = self.field("actuator_gear", 0)?.to_vec();
            let qa = self.ifield("jnt_qposadr")?;
            let da = self.ifield("jnt_dofadr")?;
            Ok(Value::list(
                (0..self.dims.nu)
                    .map(|a| {
                        // trntype 0 = joint, 1 = joint in parent frame
                        let j = if ttype[a] <= 1 && trn[2 * a] >= 0 {
                            Some(trn[2 * a] as usize)
                        } else {
                            None
                        };
                        let target = j.map(|j| self.name(Kind::Joint, j)).unwrap_or(Value::Nil);
                        let adr =
                            |v: &Vec<i32>| j.map(|j| Value::Int(v[j] as i64)).unwrap_or(Value::Nil);
                        dict(vec![
                            ("id", Value::Int(a as i64)),
                            ("name", self.name(Kind::Actuator, a)),
                            ("joint", target),
                            ("limited", Value::Bool(lim[a] != 0)),
                            ("ctrlrange", flist(&range[2 * a..2 * a + 2])),
                            ("gear", Value::Float(gear[6 * a])),
                            ("qposadr", adr(&qa)),
                            ("dofadr", adr(&da)),
                        ])
                    })
                    .collect(),
            ))
        }

        fn sensors(&self) -> Result<Value, String> {
            let adr = self.ifield("sensor_adr")?;
            let dim = self.ifield("sensor_dim")?;
            let ty = self.ifield("sensor_type")?;
            Ok(Value::list(
                (0..self.dims.nsensor)
                    .map(|s| {
                        dict(vec![
                            ("id", Value::Int(s as i64)),
                            ("name", self.name(Kind::Sensor, s)),
                            ("type", Value::Int(ty[s] as i64)),
                            ("adr", Value::Int(adr[s] as i64)),
                            ("dim", Value::Int(dim[s] as i64)),
                        ])
                    })
                    .collect(),
            ))
        }

        fn info(&self) -> Res {
            self.h()?;
            let d = self.dims;
            let o = self.options();
            Ok(dict(vec![
                ("backend", Value::str("native")),
                (
                    "engine",
                    Value::str(format!("MuJoCo {}", version().unwrap_or_default())),
                ),
                ("model", Value::str(self.path.as_str())),
                ("timestep", Value::Float(o[0])),
                ("nq", Value::Int(d.nq as i64)),
                ("nv", Value::Int(d.nv as i64)),
                ("nu", Value::Int(d.nu as i64)),
                ("na", Value::Int(d.na as i64)),
                ("nsensordata", Value::Int(d.nsensordata as i64)),
                ("envs", Value::Int(d.nenv as i64)),
                ("joints", self.joints()?),
                ("actuators", self.actuators()?),
                ("sensors", self.sensors()?),
                ("bodies", Value::list(self.names(Kind::Body, d.nbody))),
                ("geoms", Value::list(self.names(Kind::Geom, d.ngeom))),
                ("sites", Value::list(self.names(Kind::Site, d.nsite))),
                ("keyframes", Value::list(self.names(Kind::Key, d.nkey))),
                ("gravity", flist(&o[1..4])),
                ("cameras", Value::list(self.names(Kind::Camera, d.ncam))),
            ]))
        }

        /// Observation in the same shape `cosim` servers return.
        fn observe(&self, e: i32) -> Res {
            let h = self.h()?;
            let sd = self.field("sensordata", e)?.to_vec();
            let adr = self.ifield("sensor_adr")?;
            let dim = self.ifield("sensor_dim")?;
            let mut sensors = Dict::default();
            for s in 0..self.dims.nsensor {
                let a = adr[s] as usize;
                let n = dim[s] as usize;
                let key = match self.name(Kind::Sensor, s) {
                    Value::Nil => Value::str(format!("sensor{s}")),
                    v => v,
                };
                let _ = sensors.set(key, flist(&sd[a..a + n]));
            }
            let com = self.field("subtree_com", e)?;
            let com0 = com.get(0..3).map(|c| c.to_vec()).unwrap_or_default();
            let cvel = self.field("cvel", e)?;
            // cvel is [angular(3), linear(3)] at the subtree COM frame of body 0
            let comv = cvel.get(3..6).map(|c| c.to_vec()).unwrap_or_default();
            let xpos = self.field("xpos", e)?.to_vec();
            let xquat = self.field("xquat", e)?.to_vec();
            let root = if self.dims.nbody > 1 { 1 } else { 0 };
            let mut bodies = Dict::default();
            for b in 1..self.dims.nbody {
                if let Value::Str(n) = self.name(Kind::Body, b) {
                    let _ = bodies.set(Value::Str(n), flist(&xpos[3 * b..3 * b + 3]));
                }
            }
            Ok(dict(vec![
                ("time", Value::Float(unsafe { tmj_time(h, e) })),
                ("qpos", flist(self.field("qpos", e)?)),
                ("qvel", flist(self.field("qvel", e)?)),
                ("ctrl", flist(self.field("ctrl", e)?)),
                ("act", flist(self.field("act", e)?)),
                ("sensors", Value::dict(sensors)),
                ("com", flist(&com0)),
                ("com_vel", flist(&comv)),
                ("bodies", Value::dict(bodies)),
                ("act_force", flist(self.field("actuator_force", e)?)),
                ("root_pos", flist(&xpos[3 * root..3 * root + 3])),
                ("root_quat", flist(&xquat[4 * root..4 * root + 4])),
                ("contacts", self.ground_contacts(e)?),
                ("ncon", Value::Int(unsafe { tmj_ncon(h, e) } as i64)),
                ("warnings", Value::Int(unsafe { tmj_warnings(h, e) } as i64)),
            ]))
        }

        /// Per-body contact with the world body: total normal force and centre of pressure
        /// (same shape as the .RAV IDE co-simulator's `contacts`).
        fn ground_contacts(&self, e: i32) -> Res {
            let h = self.h()?;
            let gb = self.ifield("geom_bodyid")?;
            let n = unsafe { tmj_ncon(h, e) };
            let mut acc: Vec<(usize, f64, [f64; 3], i64)> = Vec::new();
            let mut c = [0.0f64; 12];
            for i in 0..n {
                if unsafe { tmj_contact(h, e, i, c.as_mut_ptr()) } == 0 || c[0] < 0.0 || c[1] < 0.0
                {
                    continue;
                }
                let (b1, b2) = (gb[c[0] as usize] as usize, gb[c[1] as usize] as usize);
                if b1 != 0 && b2 != 0 {
                    continue;
                }
                let body = if b1 == 0 { b2 } else { b1 };
                let f = c[6].abs();
                let slot = match acc.iter().position(|x| x.0 == body) {
                    Some(k) => k,
                    None => {
                        acc.push((body, 0.0, [0.0; 3], 0));
                        acc.len() - 1
                    }
                };
                let s = &mut acc[slot];
                s.1 += f;
                for k in 0..3 {
                    s.2[k] += f * c[3 + k];
                }
                s.3 += 1;
            }
            let mut out = Dict::default();
            for (body, f, mut cop, cnt) in acc {
                if f > 1e-9 {
                    for x in cop.iter_mut() {
                        *x /= f;
                    }
                }
                let name = match self.name(Kind::Body, body) {
                    Value::Nil => Value::str(format!("body{body}")),
                    v => v,
                };
                let _ = out.set(
                    name,
                    dict(vec![
                        ("force", Value::Float(f)),
                        ("cop", flist(&cop)),
                        ("n", Value::Int(cnt)),
                    ]),
                );
            }
            Ok(Value::dict(out))
        }

        fn contacts(&self, e: i32) -> Res {
            let h = self.h()?;
            let n = unsafe { tmj_ncon(h, e) };
            let mut out = Vec::with_capacity(n.max(0) as usize);
            let mut c = [0.0f64; 12];
            for i in 0..n {
                if unsafe { tmj_contact(h, e, i, c.as_mut_ptr()) } == 0 {
                    continue;
                }
                let g = |x: f64| {
                    if x >= 0.0 {
                        self.name(Kind::Geom, x as usize)
                    } else {
                        Value::Nil
                    }
                };
                out.push(dict(vec![
                    ("geom1", g(c[0])),
                    ("geom2", g(c[1])),
                    ("dist", Value::Float(c[2])),
                    ("pos", flist(&c[3..6])),
                    ("force", flist(&c[6..12])),
                ]));
            }
            Ok(Value::list(out))
        }

        fn scene(&self, e: i32) -> Res {
            let ty = self.ifield("geom_type")?;
            let body = self.ifield("geom_bodyid")?;
            let size = self.field("geom_size", 0)?.to_vec();
            let pos = self.field("geom_xpos", e)?.to_vec();
            let mat = self.field("geom_xmat", e)?.to_vec();
            let mut rgba = vec![0.0; self.dims.ngeom * 4];
            unsafe { tmj_geom_rgba(self.h.0, rgba.as_mut_ptr()) };
            const GEOMS: [&str; 9] = [
                "plane",
                "hfield",
                "sphere",
                "capsule",
                "ellipsoid",
                "cylinder",
                "box",
                "mesh",
                "sdf",
            ];
            Ok(Value::list(
                (0..self.dims.ngeom)
                    .map(|g| {
                        dict(vec![
                            ("name", self.name(Kind::Geom, g)),
                            (
                                "type",
                                Value::str(GEOMS.get(ty[g] as usize).copied().unwrap_or("?")),
                            ),
                            ("body", self.name(Kind::Body, body[g].max(0) as usize)),
                            ("size", flist(&size[3 * g..3 * g + 3])),
                            ("pos", flist(&pos[3 * g..3 * g + 3])),
                            ("mat", flist(&mat[9 * g..9 * g + 9])),
                            ("rgba", flist(&rgba[4 * g..4 * g + 4])),
                        ])
                    })
                    .collect(),
            ))
        }

        /// Steps every environment `n` times on up to `threads` OS threads.
        fn step_all(&self, n: i32, threads: usize) -> Result<(), String> {
            let h = self.h()?;
            let nenv = self.dims.nenv;
            let threads = threads.clamp(1, nenv);
            if threads == 1 {
                for e in 0..nenv {
                    unsafe { tmj_step(h, e as c_int, n) };
                }
                return Ok(());
            }
            let ptr = &self.h;
            std::thread::scope(|s| {
                for t in 0..threads {
                    s.spawn(move || {
                        let p: &Ptr = ptr;
                        let mut e = t;
                        while e < nenv {
                            // SAFETY: each env index is visited by exactly one thread.
                            unsafe { tmj_step(p.0, e as c_int, n) };
                            e += threads;
                        }
                    });
                }
            });
            Ok(())
        }
    }

    fn opt_names() -> [&'static str; 15] {
        [
            "timestep",
            "gravity_x",
            "gravity_y",
            "gravity_z",
            "wind_x",
            "wind_y",
            "wind_z",
            "density",
            "viscosity",
            "impratio",
            "tolerance",
            "iterations",
            "integrator",
            "cone",
            "solver",
        ]
    }

    /// Data fields (per environment); everything else `get`/`set` reaches is a model parameter.
    const DATA_FIELDS: &[&str] = &[
        "qpos",
        "qvel",
        "qacc",
        "ctrl",
        "act",
        "sensordata",
        "qfrc_applied",
        "xfrc_applied",
        "qfrc_actuator",
        "qfrc_bias",
        "qfrc_passive",
        "qfrc_constraint",
        "qfrc_inverse",
        "actuator_force",
        "actuator_length",
        "actuator_velocity",
        "xpos",
        "xquat",
        "xmat",
        "xipos",
        "subtree_com",
        "cvel",
        "cacc",
        "geom_xpos",
        "geom_xmat",
        "site_xpos",
        "site_xmat",
        "mocap_pos",
        "mocap_quat",
        "energy",
    ];

    /// Capability names of co-simulation protocol 2 (shared with std/mujoco and .RAV IDE).
    pub const CAPABILITIES: &[&str] = &[
        "step",
        "observe",
        "reset",
        "set_state",
        "apply_force",
        "fields",
        "snapshot",
        "jacobian",
        "mass_matrix",
        "contacts",
        "scene",
        "options",
        "inverse_dynamics",
    ];

    /// Protocol-2 methods answered by [`cosim_v2_raw`].
    pub const PROTOCOL2: &[&str] = &[
        "capabilities",
        "get",
        "set",
        "state",
        "restore",
        "option",
        "set_option",
        "jacobian",
        "mass_matrix",
        "inverse",
        "contacts",
        "scene",
        "time",
        "warnings",
    ];

    /// Answers a co-simulation protocol-2 request against an existing `mjModel`/`mjData` owned by
    /// the caller (Tulpa Field's on-device simulator). The caller must hold its own lock on the
    /// model for the duration of the call.
    ///
    /// # Safety
    /// `m` and `d` must be a valid `mjModel*` / `mjData*` pair that outlives the call.
    pub unsafe fn cosim_v2_raw(
        m: *mut std::ffi::c_void,
        d: *mut std::ffi::c_void,
        path: &str,
        method: &str,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        use serde_json::Value as J;
        if method == "capabilities" {
            return Ok(J::from(CAPABILITIES.to_vec()));
        }
        let h = tmj_wrap(m, d);
        if h.is_null() {
            return Err("cosim: no model loaded".into());
        }
        let mut dd = [0 as c_int; 14];
        tmj_dims(h, dd.as_mut_ptr());
        let u = |i: usize| dd[i].max(0) as usize;
        let mut sim = MjSim {
            h: Ptr(h),
            path: path.to_string(),
            dims: Dims {
                nq: u(0),
                nv: u(1),
                nu: u(2),
                na: u(3),
                nbody: u(4),
                njnt: u(5),
                ngeom: u(6),
                nsite: u(7),
                nsensor: u(8),
                nsensordata: u(9),
                nkey: u(10),
                ncam: u(11),
                nmocap: u(12),
                nenv: 1,
            },
            closed: false,
        };
        let p = |k: &str| {
            params
                .get(k)
                .map(crate::stdx::from_json)
                .unwrap_or(Value::Nil)
        };
        let r = match method {
            "get" => sim.call_method("get", &[p("field")]),
            "set" => {
                let field = params
                    .get("field")
                    .and_then(J::as_str)
                    .unwrap_or("")
                    .to_string();
                let r = sim.call_method("set", &[p("field"), p("values")]);
                if r.is_ok() && !DATA_FIELDS.contains(&field.as_str()) {
                    tmj_set_const(h); // derived constants follow model edits
                } else if r.is_ok() {
                    tmj_forward(h, 0);
                }
                r.map(|_| Value::Nil)
            }
            "state" => sim.call_method("state", &[]),
            "restore" => sim.call_method("restore", &[p("state")]),
            "option" => sim.call_method("option", &[]),
            "set_option" => sim.call_method("set_option", &[crate::stdx::from_json(params)]),
            "jacobian" => sim.call_method("jacobian", &[p("kind"), p("name")]),
            "mass_matrix" => sim.call_method("mass_matrix", &[]),
            "inverse" => sim.call_method("inverse", &[]),
            "contacts" => sim.call_method("contacts", &[]),
            "scene" => sim.call_method("scene", &[]),
            "time" => sim.call_method("time", &[]),
            "warnings" => sim.call_method("warnings", &[]),
            other => Err(format!("unknown method '{other}'")),
        };
        drop(sim); // frees only the non-owning handle
        r.and_then(|v| crate::stdx::to_json(&v))
    }

    impl Native for MjSim {
        fn type_name(&self) -> &'static str {
            "MjSim"
        }
        fn describe(&self) -> String {
            format!(
                "<MjSim {} nq={} nu={} envs={}>",
                self.path, self.dims.nq, self.dims.nu, self.dims.nenv
            )
        }
        fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
            let d = self.dims;
            match m {
                "info" => self.info(),
                "backend" => Ok(Value::str("native")),
                "envs" => Ok(Value::Int(d.nenv as i64)),
                "dims" => Ok(dict(vec![
                    ("nq", Value::Int(d.nq as i64)),
                    ("nv", Value::Int(d.nv as i64)),
                    ("nu", Value::Int(d.nu as i64)),
                    ("na", Value::Int(d.na as i64)),
                    ("nbody", Value::Int(d.nbody as i64)),
                    ("njnt", Value::Int(d.njnt as i64)),
                    ("ngeom", Value::Int(d.ngeom as i64)),
                    ("nsite", Value::Int(d.nsite as i64)),
                    ("nsensor", Value::Int(d.nsensor as i64)),
                    ("nsensordata", Value::Int(d.nsensordata as i64)),
                    ("nkey", Value::Int(d.nkey as i64)),
                    ("nmocap", Value::Int(d.nmocap as i64)),
                ])),
                // reset(key=nil, env=0): key may be a keyframe name or index
                "reset" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.get(1))?;
                    let key = self.key_arg(a.first())?;
                    unsafe { tmj_reset(h, e, key) };
                    self.observe(e)
                }
                "reset_all" => {
                    let h = self.h()?;
                    let key = self.key_arg(a.first())?;
                    for e in 0..d.nenv {
                        unsafe { tmj_reset(h, e as c_int, key) };
                    }
                    Ok(Value::Nil)
                }
                "observe" | "obs" => {
                    let e = self.env_arg(a.first())?;
                    self.observe(e)
                }
                // step(ctrl=nil, substeps=1, env=0) -> observation (cosim-compatible)
                "step" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.get(2))?;
                    if let Some(c) = a.first().filter(|v| !matches!(v, Value::Nil)) {
                        self.set_ctrl(c, e)?;
                    }
                    let n = a.get(1).and_then(|v| v.as_i64()).unwrap_or(1).max(1) as c_int;
                    unsafe { tmj_step(h, e, n) };
                    self.observe(e)
                }
                // advance(n=1, env=0): step without building an observation
                "advance" => {
                    let h = self.h()?;
                    let n = a.first().and_then(|v| v.as_i64()).unwrap_or(1).max(1) as c_int;
                    let e = self.env_arg(a.get(1))?;
                    unsafe { tmj_step(h, e, n) };
                    Ok(Value::Float(unsafe { tmj_time(h, e) }))
                }
                // step_all(ctrls=nil, substeps=1, threads=ncpu): ctrls is one ctrl list per env
                "step_all" => {
                    if let Some(Value::List(l)) = a.first() {
                        let l = l.borrow();
                        if l.len() != d.nenv {
                            return Err(format!(
                                "step_all: expected {} ctrl vectors, got {}",
                                d.nenv,
                                l.len()
                            ));
                        }
                        for (e, c) in l.iter().enumerate() {
                            self.set_ctrl(c, e as i32)?;
                        }
                    }
                    let n = a.get(1).and_then(|v| v.as_i64()).unwrap_or(1).max(1) as i32;
                    let threads = a
                        .get(2)
                        .and_then(|v| v.as_i64())
                        .map(|t| t.max(1) as usize)
                        .unwrap_or_else(|| {
                            std::thread::available_parallelism()
                                .map(|p| p.get())
                                .unwrap_or(1)
                        });
                    self.step_all(n, threads)?;
                    Ok(Value::Nil)
                }
                "forward" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    unsafe { tmj_forward(h, e) };
                    Ok(Value::Nil)
                }
                "inverse" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    unsafe { tmj_inverse(h, e) };
                    Ok(flist(self.field("qfrc_inverse", e)?))
                }
                "time" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    Ok(Value::Float(unsafe { tmj_time(h, e) }))
                }
                "warnings" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    Ok(Value::Int(unsafe { tmj_warnings(h, e) } as i64))
                }
                "set_ctrl" => {
                    let e = self.env_arg(a.get(1))?;
                    self.set_ctrl(a.first().ok_or("set_ctrl(ctrl)")?, e)?;
                    Ok(Value::Nil)
                }
                // set_state(qpos, qvel=nil, env=0): cosim-compatible
                "set_state" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.get(2))?;
                    if let Some(q) = a.first().filter(|v| !matches!(v, Value::Nil)) {
                        self.set_floats("qpos", &floats(q, "set_state(qpos)")?, e)?;
                    }
                    if let Some(v) = a.get(1).filter(|v| !matches!(v, Value::Nil)) {
                        self.set_floats("qvel", &floats(v, "set_state(qvel)")?, e)?;
                    }
                    unsafe { tmj_forward(h, e) };
                    Ok(Value::Nil)
                }
                // apply_force(body, force[3], torque[3], env=0): persistent xfrc_applied
                "apply_force" => {
                    let e = self.env_arg(a.get(3))?;
                    let b = self.obj(Kind::Body, a.first(), d.nbody, "apply_force(body)")?;
                    let f = match a.get(1) {
                        Some(Value::Nil) | None => vec![0.0; 3],
                        Some(v) => floats(v, "force")?,
                    };
                    let t = match a.get(2) {
                        Some(Value::Nil) | None => vec![0.0; 3],
                        Some(v) => floats(v, "torque")?,
                    };
                    if f.len() != 3 || t.len() != 3 {
                        return Err("apply_force: force and torque need 3 components".into());
                    }
                    let x = self.field_mut("xfrc_applied", e)?;
                    x[6 * b..6 * b + 3].copy_from_slice(&f);
                    x[6 * b + 3..6 * b + 6].copy_from_slice(&t);
                    Ok(Value::Nil)
                }
                // get(field, env=0) / set(field, values, env=0)
                "get" => {
                    let name = match a.first() {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => return Err("get(field)".into()),
                    };
                    let e = self.env_arg(a.get(1))?;
                    match self.field(&name, e) {
                        Ok(f) => Ok(flist(f)),
                        Err(_) => Ok(Value::list(
                            self.ifield(&name)?
                                .into_iter()
                                .map(|x| Value::Int(x as i64))
                                .collect(),
                        )),
                    }
                }
                "set" => {
                    let name = match a.first() {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => return Err("set(field, values)".into()),
                    };
                    let vals = floats(a.get(1).ok_or("set(field, values)")?, "set")?;
                    let e = self.env_arg(a.get(2))?;
                    self.set_floats(&name, &vals, e)?;
                    Ok(Value::Nil)
                }
                // get_all(field) -> one list per env
                "get_all" => {
                    let name = match a.first() {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => return Err("get_all(field)".into()),
                    };
                    let mut out = Vec::with_capacity(d.nenv);
                    for e in 0..d.nenv {
                        out.push(flist(self.field(&name, e as i32)?));
                    }
                    Ok(Value::list(out))
                }
                "set_const" => {
                    let h = self.h()?;
                    unsafe { tmj_set_const(h) };
                    Ok(Value::Nil)
                }
                "option" => {
                    self.h()?;
                    let o = self.options();
                    Ok(dict(vec![
                        ("timestep", Value::Float(o[0])),
                        ("gravity", flist(&o[1..4])),
                        ("wind", flist(&o[4..7])),
                        ("density", Value::Float(o[7])),
                        ("viscosity", Value::Float(o[8])),
                        ("impratio", Value::Float(o[9])),
                        ("tolerance", Value::Float(o[10])),
                        ("iterations", Value::Int(o[11] as i64)),
                        ("integrator", Value::Int(o[12] as i64)),
                        ("cone", Value::Int(o[13] as i64)),
                        ("solver", Value::Int(o[14] as i64)),
                    ]))
                }
                // set_option({timestep: .., gravity: [..], ...}): unknown keys are errors
                "set_option" => {
                    let h = self.h()?;
                    let Some(Value::Dict(dd)) = a.first() else {
                        return Err("set_option(dict)".into());
                    };
                    let mut o = self.options();
                    for (k, v) in dd.borrow().entries.iter() {
                        let k = k.to_string();
                        match k.as_str() {
                            "gravity" | "wind" => {
                                let xs = floats(v, &k)?;
                                if xs.len() != 3 {
                                    return Err(format!("set_option: {k} needs 3 components"));
                                }
                                let base = if k == "gravity" { 1 } else { 4 };
                                o[base..base + 3].copy_from_slice(&xs);
                            }
                            _ => {
                                let i = opt_names().iter().position(|n| *n == k).ok_or(format!(
                                    "set_option: unknown option '{k}' (timestep, gravity, wind, density, viscosity, impratio, tolerance, iterations, integrator, cone, solver)"
                                ))?;
                                o[i] = num(v, &k)?;
                            }
                        }
                    }
                    if !(o[0] > 0.0 && o[0].is_finite()) {
                        return Err("set_option: timestep must be positive".into());
                    }
                    unsafe { tmj_set_opt(h, o.as_ptr()) };
                    Ok(Value::Nil)
                }
                // state(env=0) -> full integration state; set_state_vec(state, env=0)
                "state" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    let n = unsafe { tmj_state_size(h) } as usize;
                    let mut s = vec![0.0; n];
                    unsafe { tmj_get_state(h, e, s.as_mut_ptr()) };
                    Ok(flist(&s))
                }
                "restore" => {
                    let h = self.h()?;
                    let s = floats(a.first().ok_or("restore(state)")?, "restore")?;
                    let e = self.env_arg(a.get(1))?;
                    let n = unsafe { tmj_state_size(h) } as usize;
                    if s.len() != n {
                        return Err(format!(
                            "restore: state has {} values, model needs {n}",
                            s.len()
                        ));
                    }
                    unsafe { tmj_set_state(h, e, s.as_ptr()) };
                    Ok(Value::Nil)
                }
                "copy_env" => {
                    let h = self.h()?;
                    let dst = self.env_arg(a.first())?;
                    let src = self.env_arg(a.get(1))?;
                    unsafe { tmj_copy_env(h, dst, src) };
                    Ok(Value::Nil)
                }
                // jacobian(kind="body"|"site", name_or_id, env=0) -> {jacp: 3 x nv, jacr: 3 x nv}
                "jacobian" => {
                    let h = self.h()?;
                    let kind = match a.first() {
                        Some(Value::Str(s)) => kind_of(s)?,
                        _ => return Err("jacobian(kind, name)".into()),
                    };
                    let (k, n) = match kind {
                        Kind::Body => (0, d.nbody),
                        Kind::Site => (3, d.nsite),
                        _ => return Err("jacobian: kind must be 'body' or 'site'".into()),
                    };
                    let id = self.obj(kind, a.get(1), n, "jacobian")?;
                    let e = self.env_arg(a.get(2))?;
                    let mut jp = vec![0.0; 3 * d.nv];
                    let mut jr = vec![0.0; 3 * d.nv];
                    unsafe { tmj_jac(h, e, k, id as c_int, jp.as_mut_ptr(), jr.as_mut_ptr()) };
                    Ok(dict(vec![
                        ("jacp", rows(&jp, d.nv)),
                        ("jacr", rows(&jr, d.nv)),
                    ]))
                }
                "mass_matrix" => {
                    let h = self.h()?;
                    let e = self.env_arg(a.first())?;
                    let mut mm = vec![0.0; d.nv * d.nv];
                    unsafe { tmj_full_m(h, e, mm.as_mut_ptr()) };
                    Ok(rows(&mm, d.nv))
                }
                "contacts" => {
                    let e = self.env_arg(a.first())?;
                    self.contacts(e)
                }
                "scene" => {
                    let e = self.env_arg(a.first())?;
                    self.scene(e)
                }
                // id(kind, name) / name(kind, id)
                "id" => {
                    let kind = match a.first() {
                        Some(Value::Str(s)) => kind_of(s)?,
                        _ => return Err("id(kind, name)".into()),
                    };
                    let Some(Value::Str(s)) = a.get(1) else {
                        return Err("id(kind, name)".into());
                    };
                    let c = cstr(s)?;
                    Ok(Value::Int(
                        unsafe { tmj_id(self.h()?, kind as c_int, c.as_ptr()) } as i64,
                    ))
                }
                "name" => {
                    self.h()?;
                    let kind = match a.first() {
                        Some(Value::Str(s)) => kind_of(s)?,
                        _ => return Err("name(kind, id)".into()),
                    };
                    let id = a.get(1).and_then(|v| v.as_i64()).ok_or("name(kind, id)")?;
                    if id < 0 {
                        return Ok(Value::Nil);
                    }
                    Ok(self.name(kind, id as usize))
                }
                "joints" => self.joints(),
                "actuators" => self.actuators(),
                "sensors" => self.sensors(),
                "save_xml" => {
                    let h = self.h()?;
                    let Some(Value::Str(p)) = a.first() else {
                        return Err("save_xml(path)".into());
                    };
                    let c = cstr(p)?;
                    let mut err = vec![0 as c_char; 1024];
                    if unsafe { tmj_save_xml(h, c.as_ptr(), err.as_mut_ptr(), err.len() as c_int) }
                        == 0
                    {
                        let msg = unsafe { CStr::from_ptr(err.as_ptr()) }
                            .to_string_lossy()
                            .into_owned();
                        return Err(format!("save_xml: {msg}"));
                    }
                    Ok(Value::Nil)
                }
                "close" => {
                    self.closed = true;
                    Ok(Value::Nil)
                }
                "plot" | "log" => Ok(Value::Nil), // cosim-compatible no-ops: use tlm:: for telemetry
                _ => Err(format!("MjSim has no method '{m}'")),
            }
        }
    }
}

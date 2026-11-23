// tulpa_mj.c: a small, stable C ABI over the MuJoCo C API for Tulpa's `mujoco::` module.
//
// Why a shim rather than raw Rust FFI: mjModel and mjData are large structs whose layout changes
// between MuJoCo releases. This file is compiled against the *installed* MuJoCo headers (see
// build.rs), so every field offset is right for the library it links against, and the Rust side
// only sees opaque handles, named fields and plain arrays.
//
// One handle owns one mjModel and `nenv` mjData instances (parallel environments). mjModel is
// read-only during stepping, so environments can be stepped concurrently from different threads
// as long as each thread touches distinct environment indices.

#include <mujoco/mujoco.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
  mjModel* m;
  mjData** d;
  int nenv;
  int owns;  // 0 for tmj_wrap: the model/data belong to someone else
} tmj_handle;

const char* tmj_version(void) { return mj_versionString(); }

static void set_err(char* err, int errlen, const char* msg) {
  if (err && errlen > 0) {
    strncpy(err, msg, (size_t)errlen - 1);
    err[errlen - 1] = 0;
  }
}

// Loads an MJCF or URDF file (MuJoCo's compiler accepts both). Returns NULL and fills `err`.
tmj_handle* tmj_load(const char* path, int nenv, char* err, int errlen) {
  if (nenv < 1) nenv = 1;
  char e[1024] = {0};
  mjModel* m = mj_loadXML(path, NULL, e, sizeof(e));
  if (!m) {
    set_err(err, errlen, e[0] ? e : "mj_loadXML failed");
    return NULL;
  }
  tmj_handle* h = (tmj_handle*)calloc(1, sizeof(tmj_handle));
  h->m = m;
  h->nenv = nenv;
  h->owns = 1;
  h->d = (mjData**)calloc((size_t)nenv, sizeof(mjData*));
  for (int i = 0; i < nenv; i++) {
    h->d[i] = mj_makeData(m);
    if (!h->d[i]) {
      for (int j = 0; j < i; j++) mj_deleteData(h->d[j]);
      free(h->d);
      mj_deleteModel(m);
      free(h);
      set_err(err, errlen, "mj_makeData failed (out of memory?)");
      return NULL;
    }
    mj_forward(m, h->d[i]);
  }
  if (e[0]) set_err(err, errlen, e);  // compiler warning: returned alongside a valid model
  return h;
}

// A non-owning handle over an existing model/data pair (e.g. Tulpa Field's on-device simulator),
// so the same field/state/dynamics code serves it. tmj_free releases only the handle.
tmj_handle* tmj_wrap(mjModel* m, mjData* d) {
  if (!m || !d) return NULL;
  tmj_handle* h = (tmj_handle*)calloc(1, sizeof(tmj_handle));
  h->m = m;
  h->nenv = 1;
  h->owns = 0;
  h->d = (mjData**)calloc(1, sizeof(mjData*));
  h->d[0] = d;
  return h;
}

void tmj_free(tmj_handle* h) {
  if (!h) return;
  if (h->owns) {
    for (int i = 0; i < h->nenv; i++) mj_deleteData(h->d[i]);
    mj_deleteModel(h->m);
  }
  free(h->d);
  free(h);
}

int tmj_save_xml(tmj_handle* h, const char* path, char* err, int errlen) {
  char e[1024] = {0};
  int ok = mj_saveLastXML(path, h->m, e, sizeof(e));
  if (!ok) set_err(err, errlen, e[0] ? e : "mj_saveLastXML failed");
  return ok;
}

// ---------------------------------------------------------------------------- dimensions

// Writes 14 sizes: nq nv nu na nbody njnt ngeom nsite nsensor nsensordata nkey ncam nmocap nenv
void tmj_dims(const tmj_handle* h, int* out) {
  const mjModel* m = h->m;
  int v[14] = {m->nq,      m->nv,          m->nu,   m->na,   m->nbody,  m->njnt, m->ngeom,
               m->nsite,   m->nsensor,     m->nsensordata, m->nkey, m->ncam, m->nmocap, h->nenv};
  memcpy(out, v, sizeof(v));
}

// Object kinds, numbered for the Rust side (independent of the mjtObj enum's values).
static int obj_type(int kind) {
  switch (kind) {
    case 0: return mjOBJ_BODY;
    case 1: return mjOBJ_JOINT;
    case 2: return mjOBJ_GEOM;
    case 3: return mjOBJ_SITE;
    case 4: return mjOBJ_ACTUATOR;
    case 5: return mjOBJ_SENSOR;
    case 6: return mjOBJ_KEY;
    case 7: return mjOBJ_CAMERA;
    default: return -1;
  }
}

const char* tmj_name(const tmj_handle* h, int kind, int id) {
  int t = obj_type(kind);
  if (t < 0) return NULL;
  return mj_id2name(h->m, t, id);
}

int tmj_id(const tmj_handle* h, int kind, const char* name) {
  int t = obj_type(kind);
  if (t < 0) return -1;
  return mj_name2id(h->m, t, name);
}

// ---------------------------------------------------------------------------- options

// Physics options as a flat vector:
// timestep, gravity[3], wind[3], density, viscosity, impratio, tolerance, iterations, integrator,
// cone, solver
#define TMJ_NOPT 15
int tmj_nopt(void) { return TMJ_NOPT; }

void tmj_get_opt(const tmj_handle* h, double* o) {
  const mjOption* p = &h->m->opt;
  o[0] = p->timestep;
  for (int i = 0; i < 3; i++) o[1 + i] = p->gravity[i];
  for (int i = 0; i < 3; i++) o[4 + i] = p->wind[i];
  o[7] = p->density;
  o[8] = p->viscosity;
  o[9] = p->impratio;
  o[10] = p->tolerance;
  o[11] = p->iterations;
  o[12] = p->integrator;
  o[13] = p->cone;
  o[14] = p->solver;
}

void tmj_set_opt(tmj_handle* h, const double* o) {
  mjOption* p = &h->m->opt;
  p->timestep = o[0];
  for (int i = 0; i < 3; i++) p->gravity[i] = o[1 + i];
  for (int i = 0; i < 3; i++) p->wind[i] = o[4 + i];
  p->density = o[7];
  p->viscosity = o[8];
  p->impratio = o[9];
  p->tolerance = o[10];
  p->iterations = (int)o[11];
  p->integrator = (int)o[12];
  p->cone = (int)o[13];
  p->solver = (int)o[14];
}

// ---------------------------------------------------------------------------- simulation

static mjData* env(const tmj_handle* h, int e) {
  return (e >= 0 && e < h->nenv) ? h->d[e] : NULL;
}

int tmj_reset(tmj_handle* h, int e, int key) {
  mjData* d = env(h, e);
  if (!d) return 0;
  if (key >= 0) {
    if (key >= h->m->nkey) return 0;
    mj_resetDataKeyframe(h->m, d, key);
  } else {
    mj_resetData(h->m, d);
  }
  mj_forward(h->m, d);
  return 1;
}

int tmj_step(tmj_handle* h, int e, int n) {
  mjData* d = env(h, e);
  if (!d) return 0;
  for (int i = 0; i < n; i++) mj_step(h->m, d);
  return 1;
}

int tmj_forward(tmj_handle* h, int e) {
  mjData* d = env(h, e);
  if (!d) return 0;
  mj_forward(h->m, d);
  return 1;
}

int tmj_inverse(tmj_handle* h, int e) {
  mjData* d = env(h, e);
  if (!d) return 0;
  mj_inverse(h->m, d);
  return 1;
}

double tmj_time(const tmj_handle* h, int e) {
  mjData* d = env(h, e);
  return d ? d->time : 0.0;
}

// Number of MuJoCo warnings raised in this environment (instability, contact overflow, ...).
int tmj_warnings(const tmj_handle* h, int e) {
  mjData* d = env(h, e);
  if (!d) return 0;
  int n = 0;
  for (int i = 0; i < mjNWARNING; i++) n += d->warning[i].number;
  return n;
}

// ---------------------------------------------------------------------------- state snapshots

int tmj_state_size(const tmj_handle* h) { return mj_stateSize(h->m, mjSTATE_INTEGRATION); }

int tmj_get_state(const tmj_handle* h, int e, double* out) {
  mjData* d = env(h, e);
  if (!d) return 0;
  mj_getState(h->m, d, out, mjSTATE_INTEGRATION);
  return 1;
}

int tmj_set_state(tmj_handle* h, int e, const double* in) {
  mjData* d = env(h, e);
  if (!d) return 0;
  mj_setState(h->m, d, in, mjSTATE_INTEGRATION);
  mj_forward(h->m, d);
  return 1;
}

int tmj_copy_env(tmj_handle* h, int dst, int src) {
  mjData* a = env(h, dst);
  mjData* b = env(h, src);
  if (!a || !b) return 0;
  if (a != b) mj_copyData(a, h->m, b);
  return 1;
}

// ---------------------------------------------------------------------------- named fields

// Mutable mjtNum arrays, by name. Data fields need a valid environment; model fields ignore it.
// Returns NULL for an unknown name or environment. `len` receives the element count.
double* tmj_field(tmj_handle* h, int e, const char* name, int* len) {
  const mjModel* m = h->m;
  mjModel* mm = h->m;
  mjData* d = env(h, e);
#define D(field, n)                                   \
  if (!strcmp(name, #field)) {                        \
    if (!d) return NULL;                              \
    *len = (n);                                       \
    return d->field;                                  \
  }
#define M(field, n)                                   \
  if (!strcmp(name, #field)) {                        \
    *len = (n);                                       \
    return mm->field;                                 \
  }
  D(qpos, m->nq)
  D(qvel, m->nv)
  D(qacc, m->nv)
  D(ctrl, m->nu)
  D(act, m->na)
  D(sensordata, m->nsensordata)
  D(qfrc_applied, m->nv)
  D(xfrc_applied, m->nbody * 6)
  D(qfrc_actuator, m->nv)
  D(qfrc_bias, m->nv)
  D(qfrc_passive, m->nv)
  D(qfrc_constraint, m->nv)
  D(qfrc_inverse, m->nv)
  D(actuator_force, m->nu)
  D(actuator_length, m->nu)
  D(actuator_velocity, m->nu)
  D(xpos, m->nbody * 3)
  D(xquat, m->nbody * 4)
  D(xmat, m->nbody * 9)
  D(xipos, m->nbody * 3)
  D(subtree_com, m->nbody * 3)
  D(cvel, m->nbody * 6)
  D(cacc, m->nbody * 6)
  D(geom_xpos, m->ngeom * 3)
  D(geom_xmat, m->ngeom * 9)
  D(site_xpos, m->nsite * 3)
  D(site_xmat, m->nsite * 9)
  D(mocap_pos, m->nmocap * 3)
  D(mocap_quat, m->nmocap * 4)
  D(energy, 2)
  M(qpos0, m->nq)
  M(body_mass, m->nbody)
  M(body_inertia, m->nbody * 3)
  M(body_pos, m->nbody * 3)
  M(body_quat, m->nbody * 4)
  M(jnt_range, m->njnt * 2)
  M(jnt_stiffness, m->njnt)
  M(dof_damping, m->nv)
  M(dof_armature, m->nv)
  M(dof_frictionloss, m->nv)
  M(geom_size, m->ngeom * 3)
  M(geom_friction, m->ngeom * 3)
  M(geom_pos, m->ngeom * 3)
  M(actuator_ctrlrange, m->nu * 2)
  M(actuator_forcerange, m->nu * 2)
  M(actuator_gear, m->nu * 6)
  M(actuator_gainprm, m->nu * mjNGAIN)
  M(actuator_biasprm, m->nu * mjNBIAS)
  M(sensor_noise, m->nsensor)
  M(key_qpos, m->nkey * m->nq)
  M(key_ctrl, m->nkey * m->nu)
#undef D
#undef M
  return NULL;
}

// Integer metadata (copied out; mjtBool and float sources are converted). Returns the element
// count, or -1 for an unknown name. Copies at most `cap` elements.
int tmj_ifield(const tmj_handle* h, const char* name, int* out, int cap) {
  const mjModel* m = h->m;
#define I(field, n)                                     \
  if (!strcmp(name, #field)) {                          \
    int k = (n);                                        \
    for (int i = 0; i < k && i < cap; i++) out[i] = (int)m->field[i]; \
    return k;                                           \
  }
  I(jnt_type, m->njnt)
  I(jnt_qposadr, m->njnt)
  I(jnt_dofadr, m->njnt)
  I(jnt_bodyid, m->njnt)
  I(jnt_limited, m->njnt)
  I(body_parentid, m->nbody)
  I(body_jntnum, m->nbody)
  I(geom_type, m->ngeom)
  I(geom_bodyid, m->ngeom)
  I(site_bodyid, m->nsite)
  I(actuator_trntype, m->nu)
  I(actuator_trnid, m->nu * 2)
  I(actuator_ctrllimited, m->nu)
  I(actuator_dyntype, m->nu)
  I(sensor_type, m->nsensor)
  I(sensor_objid, m->nsensor)
  I(sensor_adr, m->nsensor)
  I(sensor_dim, m->nsensor)
#undef I
  return -1;
}

int tmj_geom_rgba(const tmj_handle* h, double* out) {
  for (int i = 0; i < h->m->ngeom * 4; i++) out[i] = h->m->geom_rgba[i];
  return h->m->ngeom * 4;
}

// ---------------------------------------------------------------------------- dynamics

int tmj_jac(const tmj_handle* h, int e, int kind, int id, double* jacp, double* jacr) {
  mjData* d = env(h, e);
  if (!d) return 0;
  if (kind == 0) {
    if (id < 0 || id >= h->m->nbody) return 0;
    mj_jacBody(h->m, d, jacp, jacr, id);
  } else if (kind == 3) {
    if (id < 0 || id >= h->m->nsite) return 0;
    mj_jacSite(h->m, d, jacp, jacr, id);
  } else {
    return 0;
  }
  return 1;
}

int tmj_full_m(const tmj_handle* h, int e, double* out) {
  mjData* d = env(h, e);
  if (!d) return 0;
  mj_fullM(h->m, d, out);
  return 1;
}

int tmj_ncon(const tmj_handle* h, int e) {
  mjData* d = env(h, e);
  return d ? d->ncon : 0;
}

// Contact i as 12 numbers: geom0, geom1, dist, pos[3], force[6] (contact frame).
int tmj_contact(const tmj_handle* h, int e, int i, double* out) {
  mjData* d = env(h, e);
  if (!d || i < 0 || i >= d->ncon) return 0;
  const mjContact* c = &d->contact[i];
  out[0] = c->geom[0];
  out[1] = c->geom[1];
  out[2] = c->dist;
  for (int k = 0; k < 3; k++) out[3 + k] = c->pos[k];
  mjtNum f[6];
  mj_contactForce(h->m, d, i, f);
  for (int k = 0; k < 6; k++) out[6 + k] = f[k];
  return 1;
}

int tmj_set_const(tmj_handle* h) {
  // Recompute derived constants after editing model fields (masses, qpos0, ...).
  mj_setConst(h->m, h->d[0]);
  for (int i = 0; i < h->nenv; i++) mj_forward(h->m, h->d[i]);
  return 1;
}

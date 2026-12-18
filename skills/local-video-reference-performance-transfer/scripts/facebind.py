#!/usr/bin/env python3
"""Face binding: mocapface channels -> Fac_ morph weights.

The moving mechanism (estate rule 10 — the mechanism is named here):
the clip carries the pipeline's mocapface parameter curves (ARKit-
style blendshape names from MediaPipe FaceLandmarker). This module
is a fixed, documented linear map from those parameters to the
rig's Fac_ panel weights. Decomposition choices:

  blink: the common mode min(blinkL, blinkR) drives Fac_Eye_Close
  (both eyes together); the differential drives the per-side wink
  morphs, gated by (1 - other side's blink) so a full blink never
  reads as a double wink. This is what makes the reference's
  one-eye wink land on one eye.
  wide eyes -> Fac_Eye_Surprised + eyelid raise; squint ->
  Fac_Eye_SmileClose (the smiling-eye morph).
  jawOpen splits into Fac_Mth_Open (direct) + Fac_Mth_Aa (the open
  vowel shape). Smile average -> Fac_Mth_Smile; per-side smile ->
  the corner-up morphs. Pucker -> Fac_Mth_Uu; funnel -> Fac_Mth_Oo.
  Brows: inner-up -> Fac_Ebr_Up; down -> Fac_Ebr_Down + a share of
  Fac_Ebr_Angry.

NAMED LOSS: cheekPuff has no corresponding morph on this panel and
is left unbound (counted in the record, never faked).

All gains are constants of the method (table below), outputs are
clamped to [0, 1]; the map is a pure function of the parameter
curves, so baked face keys are deterministic.
"""
import numpy as np

# gain table (method constants)
G = {
    "eye_close": 1.00,
    "eye_wink": 1.00,
    "eye_surprised": 0.85,
    "eye_surprised_midup": 0.50,
    "eye_smileclose": 0.80,
    "mth_open": 0.90,
    "mth_aa": 0.50,
    "mth_smile": 0.85,
    "mth_corner_up": 0.60,
    "mth_uu": 0.80,
    "mth_oo": 0.80,
    "ebr_up": 0.90,
    "ebr_down": 0.70,
    "ebr_angry": 0.40,
}

UNBOUND = ["cheekPuff"]  # no target morph on the Fac_ panel


def bind(params):
    """params: dict name -> (N,) float array (mocapface curves).
    Returns dict Fac_ morph name -> (N,) weights in [0,1]. Missing
    input parameters are treated as zero curves."""
    names = set(params)
    N = len(next(iter(params.values()))) if params else 0

    def get(n):
        if n in params:
            return np.asarray(params[n], dtype=np.float64)
        return np.zeros(N)

    bl = np.clip(get("eyeBlinkLeft"), 0, 1)
    br = np.clip(get("eyeBlinkRight"), 0, 1)
    wl = np.clip(get("eyeWideLeft"), 0, 1)
    wr = np.clip(get("eyeWideRight"), 0, 1)
    sl = np.clip(get("eyeSquintLeft"), 0, 1)
    sr = np.clip(get("eyeSquintRight"), 0, 1)
    jaw = np.clip(get("jawOpen"), 0, 1)
    sml = np.clip(get("mouthSmileLeft"), 0, 1)
    smr = np.clip(get("mouthSmileRight"), 0, 1)
    fun = np.clip(get("mouthFunnel"), 0, 1)
    puc = np.clip(get("mouthPucker"), 0, 1)
    biu = np.clip(get("browInnerUp"), 0, 1)
    bdl = np.clip(get("browDownLeft"), 0, 1)
    bdr = np.clip(get("browDownRight"), 0, 1)

    both = np.minimum(bl, br)
    wink_l = np.clip(bl - br, 0, 1) * (1.0 - br)
    wink_r = np.clip(br - bl, 0, 1) * (1.0 - bl)
    wide = 0.5 * (wl + wr)
    squint = 0.5 * (sl + sr)
    smile = 0.5 * (sml + smr)
    brow_down = 0.5 * (bdl + bdr)

    out = {
        "Fac_Eye_Close": both * G["eye_close"],
        "Fac_Eye_L_Wink": wink_l * G["eye_wink"],
        "Fac_Eye_R_Wink": wink_r * G["eye_wink"],
        "Fac_Eye_Surprised": wide * G["eye_surprised"],
        "Fac_Eye_L_MidUp": wl * G["eye_surprised_midup"],
        "Fac_Eye_R_MidUp": wr * G["eye_surprised_midup"],
        "Fac_Eye_SmileClose": squint * G["eye_smileclose"],
        "Fac_Mth_Open": jaw * G["mth_open"],
        "Fac_Mth_Aa": jaw * G["mth_aa"],
        "Fac_Mth_Smile": smile * G["mth_smile"],
        "Fac_Mth_L_Up": sml * G["mth_corner_up"],
        "Fac_Mth_R_Up": smr * G["mth_corner_up"],
        "Fac_Mth_Uu": puc * G["mth_uu"],
        "Fac_Mth_Oo": fun * G["mth_oo"],
        "Fac_Ebr_Up": biu * G["ebr_up"],
        "Fac_Ebr_Down": brow_down * G["ebr_down"],
        "Fac_Ebr_Angry": brow_down * G["ebr_angry"],
    }
    return {k: np.clip(v, 0.0, 1.0) for k, v in out.items()}


def param_curves_from_clip(doc):
    """Extract mocapface curves from a frozen/draft clip document.
    Clip convention (emit.build_clip): target kind 'parameter',
    name 'mocapface.<ParamName>', property 'value'."""
    curves = {}
    for ch in doc["channels"]:
        t = ch["target"]
        if t.get("kind") == "parameter" \
                and str(t.get("name", "")).startswith("mocapface."):
            curves[t["name"][len("mocapface."):]] = np.array(
                [k["value"] for k in ch["keys"]], dtype=np.float64)
    return curves

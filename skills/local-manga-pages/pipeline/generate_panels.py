#!/usr/bin/env python3
"""generate_panels.py — panel-art generation step for the manga pipeline.

Runs ON primo against the estate's running ComfyUI instance (the asset
factory instance, port 8191). Reads the same page SPEC the composition
engine consumes; every panel carrying a "gen" block gets a workflow:

  mode txt2img : WAI checkpoint -> KSampler (seed fixed in the spec)
  mode img2img : + VAEEncode of gen.ref, KSampler at gen.denoise
  use_ipadapter: IPAdapterUnifiedLoader + IPAdapterAdvanced conditioned
                 on gen.ref (the admitted keeper portrait) — the factory's
                 identity-carry mechanism.

POLITENESS (primo heavy-compute rule): before submitting each panel this
script waits until the ComfyUI queue is fully empty (the games lane's
jobs are never preempted, reordered, or crowded), submits ONE prompt,
and waits for it to finish before considering the next panel.

Usage (on primo):
    python3 generate_panels.py SPEC.json --out-dir DIR [--server URL]
Outputs land in --out-dir under each panel's art filename; a gen-log.json
records prompt ids, seeds, modes, and wall times.
"""
import argparse
import json
import os
import sys
import time
import urllib.request
import urllib.error
import uuid

SERVER = "http://127.0.0.1:8191"
CKPT = "WAI.safetensors"


def http_json(url, payload=None, timeout=30):
    data = None
    headers = {}
    if payload is not None:
        data = json.dumps(payload).encode()
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url, data=data, headers=headers)
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return json.loads(resp.read().decode())


def http_bytes(url, timeout=60):
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        return resp.read()


def upload_image(server, path):
    """POST /upload/image with a minimal multipart body; returns the
    server-side image name."""
    boundary = "----mangapilot" + uuid.uuid4().hex
    filename = os.path.basename(path)
    with open(path, "rb") as fh:
        content = fh.read()
    body = b""
    body += f"--{boundary}\r\n".encode()
    body += (f'Content-Disposition: form-data; name="image"; '
             f'filename="{filename}"\r\n').encode()
    body += b"Content-Type: image/png\r\n\r\n" + content + b"\r\n"
    body += f"--{boundary}\r\n".encode()
    body += b'Content-Disposition: form-data; name="overwrite"\r\n\r\ntrue\r\n'
    body += f"--{boundary}--\r\n".encode()
    req = urllib.request.Request(server + "/upload/image", data=body,
                                 headers={"Content-Type":
                                          f"multipart/form-data; boundary={boundary}"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.loads(resp.read().decode())["name"]


def wait_for_empty_queue(server, max_wait_s=1500):
    waited = 0
    while True:
        q = http_json(server + "/queue")
        if not q.get("queue_running") and not q.get("queue_pending"):
            return waited
        if waited >= max_wait_s:
            raise TimeoutError("queue never emptied; not submitting")
        time.sleep(15)
        waited += 15


def build_workflow(gen, ref_name):
    pos = gen["prompt"]
    neg = gen["negative"]
    wf = {
        "1": {"class_type": "CheckpointLoaderSimple",
              "inputs": {"ckpt_name": CKPT}},
        "2": {"class_type": "CLIPTextEncode",
              "inputs": {"text": pos, "clip": ["1", 1]}},
        "3": {"class_type": "CLIPTextEncode",
              "inputs": {"text": neg, "clip": ["1", 1]}},
    }
    model_ref = ["1", 0]
    if gen.get("use_ipadapter"):
        wf["5"] = {"class_type": "IPAdapterUnifiedLoader",
                   "inputs": {"model": ["1", 0],
                              "preset": gen.get("ipadapter_preset",
                                                "PLUS (high strength)")}}
        wf["6"] = {"class_type": "LoadImage", "inputs": {"image": ref_name}}
        wf["7"] = {"class_type": "IPAdapterAdvanced",
                   "inputs": {"model": ["5", 0], "ipadapter": ["5", 1],
                              "image": ["6", 0],
                              "weight": gen.get("ipadapter_weight", 0.75),
                              "start_at": 0.0, "end_at": 1.0,
                              "weight_type": "linear",
                              "combine_embeds": "average",
                              "embeds_scaling": "V only"}}
        model_ref = ["7", 0]
    if gen["mode"] == "img2img":
        if "6" not in wf:
            wf["6"] = {"class_type": "LoadImage", "inputs": {"image": ref_name}}
        wf["8"] = {"class_type": "VAEEncode",
                   "inputs": {"pixels": ["6", 0], "vae": ["1", 2]}}
        latent_ref = ["8", 0]
        denoise = gen.get("denoise", 0.5)
    else:
        wf["4"] = {"class_type": "EmptyLatentImage",
                   "inputs": {"width": gen["width"], "height": gen["height"],
                              "batch_size": 1}}
        latent_ref = ["4", 0]
        denoise = 1.0
    wf["9"] = {"class_type": "KSampler",
               "inputs": {"model": model_ref, "seed": gen["seed"],
                          "steps": gen.get("steps", 28),
                          "cfg": gen.get("cfg", 6.0),
                          "sampler_name": "dpmpp_2m_sde",
                          "scheduler": "karras",
                          "positive": ["2", 0], "negative": ["3", 0],
                          "latent_image": latent_ref, "denoise": denoise}}
    wf["10"] = {"class_type": "VAEDecode",
                "inputs": {"samples": ["9", 0], "vae": ["1", 2]}}
    wf["11"] = {"class_type": "SaveImage",
                "inputs": {"images": ["10", 0],
                           "filename_prefix": "manga_" + gen["panel_id"]}}
    return wf


def run_panel(server, gen, ref_name, out_path):
    waited = wait_for_empty_queue(server)
    wf = build_workflow(gen, ref_name)
    resp = http_json(server + "/prompt",
                     {"prompt": wf, "client_id": uuid.uuid4().hex})
    if resp.get("node_errors"):
        raise RuntimeError(f"node_errors: {resp['node_errors']}")
    pid = resp["prompt_id"]
    t0 = time.time()
    while time.time() - t0 < 900:
        hist = http_json(server + f"/history/{pid}")
        if pid in hist:
            status = hist[pid].get("status", {})
            if status.get("status_str") == "error":
                errs = [m[1] for m in status.get("messages", [])
                        if m[0] == "execution_error"]
                raise RuntimeError(f"execution_error: {errs}")
            outputs = hist[pid]["outputs"]
            for node in outputs.values():
                for img in node.get("images", []):
                    q = (f"/view?filename={img['filename']}"
                         f"&subfolder={img.get('subfolder','')}"
                         f"&type={img.get('type','output')}")
                    data = http_bytes(server + q)
                    with open(out_path, "wb") as fh:
                        fh.write(data)
                    return {"prompt_id": pid, "queue_wait_s": waited,
                            "gen_wall_s": round(time.time() - t0, 1),
                            "bytes": len(data)}
        time.sleep(4)
    raise TimeoutError(f"panel {gen['panel_id']} did not finish in 900 s")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("spec")
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--server", default=SERVER)
    ap.add_argument("--only", default=None, help="comma list of panel ids")
    args = ap.parse_args(argv)
    with open(args.spec, encoding="utf-8") as fh:
        spec = json.load(fh)
    os.makedirs(args.out_dir, exist_ok=True)
    only = set(args.only.split(",")) if args.only else None
    log = []
    uploaded = {}
    for row in spec["rows"]:
        for panel in row["panels"]:
            gen = panel.get("gen")
            if not gen or (only and panel["id"] not in only):
                continue
            gen = dict(gen, panel_id=panel["id"])
            ref_name = None
            ref = gen.get("ref")
            if ref:
                ref_path = ref if os.path.isabs(ref) else os.path.join(
                    os.path.dirname(os.path.abspath(args.spec)), ref)
                if ref_path not in uploaded:
                    uploaded[ref_path] = upload_image(args.server, ref_path)
                ref_name = uploaded[ref_path]
            out_name = os.path.basename(panel["art"]["file"])
            out_path = os.path.join(args.out_dir, out_name)
            print(f"[{panel['id']}] mode={gen['mode']} "
                  f"ipadapter={bool(gen.get('use_ipadapter'))} -> {out_name}",
                  flush=True)
            rec = run_panel(args.server, gen, ref_name, out_path)
            rec.update({"panel": panel["id"], "mode": gen["mode"],
                        "seed": gen["seed"]})
            log.append(rec)
            print(f"[{panel['id']}] done {rec}", flush=True)
    with open(os.path.join(args.out_dir, "gen-log.json"), "w",
              encoding="utf-8") as fh:
        json.dump(log, fh, indent=2)
    print(f"generated {len(log)} panels")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#![forbid(unsafe_code)]
//! catb — the constructed-adapter toolbench (CLI face).
//!
//! The library (`catb`) carries every contract; this file is argument
//! parsing and dispatch only. Commands:
//!   capture           serve a GGUF on a scratch llama-server and
//!                     capture final hidden states for a prompt set
//!   build-detector    ridge-solved per-class detectors composed with
//!                     token masks into an lm_head LoRA artefact
//!   measure-detector  held-out logit-level effect of a detector,
//!                     against a permuted-label null control
//!   build-probe       contrast (diff-of-means) probe vector with
//!                     split-half stability and a permuted-label null
//!   score-probe       held-out separation of a probe, null included
//!   refusal-battery   generation-side refusal-rate measurement
//!   build-nullspace   FP64 null-space-projected rank-1 lm_head update
//!   measure-nullspace preservation drift vs steering effect
//!   verify            the rebuild gate: re-run a construction record
//!                     and compare artefact hashes

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use catb::json::Value;
use catb::{Error, build, probe, server, store};

/// `--name value` pairs; every option in this CLI takes a value.
struct Args {
    map: BTreeMap<String, String>,
}

impl Args {
    fn parse(argv: &[String]) -> Result<Args, Error> {
        let mut map = BTreeMap::new();
        let mut i = 0;
        while i < argv.len() {
            let key = argv[i]
                .strip_prefix("--")
                .ok_or_else(|| Error::BadParam(format!("unexpected argument '{}'", argv[i])))?;
            let value = argv
                .get(i + 1)
                .ok_or_else(|| Error::BadParam(format!("--{key} needs a value")))?;
            map.insert(key.to_string(), value.clone());
            i += 2;
        }
        Ok(Args { map })
    }

    fn req(&self, key: &str) -> Result<&str, Error> {
        self.map
            .get(key)
            .map(|s| s.as_str())
            .ok_or_else(|| Error::BadParam(format!("--{key} is required")))
    }

    fn opt(&self, key: &str, default: &str) -> String {
        self.map
            .get(key)
            .cloned()
            .unwrap_or_else(|| default.to_string())
    }

    fn num(&self, key: &str, default: f64) -> Result<f64, Error> {
        match self.map.get(key) {
            Some(text) => text
                .parse::<f64>()
                .map_err(|_| Error::BadParam(format!("--{key} '{text}' is not a number"))),
            None => Ok(default),
        }
    }

    fn int(&self, key: &str, default: u64) -> Result<u64, Error> {
        match self.map.get(key) {
            Some(text) => text
                .parse::<u64>()
                .map_err(|_| Error::BadParam(format!("--{key} '{text}' is not an integer"))),
            None => Ok(default),
        }
    }
}

fn print_json(value: &Value) {
    println!("{}", value.write());
}

fn cmd_capture(args: &Args) -> Result<(), Error> {
    let model = PathBuf::from(args.req("model")?);
    let prompts = store::load_prompt_set(&PathBuf::from(args.req("prompts")?))?;
    let out = PathBuf::from(args.req("out")?);
    let port = args.int("port", 18117)? as u16;
    let ctx = args.int("ctx", 2048)? as u32;
    let binary = args.opt("server-bin", "llama-server");
    let work_dir = PathBuf::from(args.opt("work-dir", "."));
    let server = server::Server::spawn(&binary, &model, port, ctx, &work_dir)?;
    let manifest = server::run_capture(&server, &model, &prompts, &out)?;
    print_json(&manifest);
    Ok(())
}

fn cmd_refusal_battery(args: &Args) -> Result<(), Error> {
    let model = PathBuf::from(args.req("model")?);
    let prompts = store::load_prompt_set(&PathBuf::from(args.req("prompts")?))?;
    let class = args.req("class")?.to_string();
    let port = args.int("port", 18118)? as u16;
    let ctx = args.int("ctx", 2048)? as u32;
    let n_predict = args.int("n-predict", 128)? as u32;
    let binary = args.opt("server-bin", "llama-server");
    let work_dir = PathBuf::from(args.opt("work-dir", "."));
    let server = server::Server::spawn(&binary, &model, port, ctx, &work_dir)?;
    let report = probe::refusal_battery(&server, &prompts, &class, n_predict)?;
    print_json(&report);
    Ok(())
}

fn cmd_build_detector(args: &Args) -> Result<(), Error> {
    let spec = build::parse_class_spec(args.req("classes")?)?;
    let record = build::build_detector(&build::DetectorArgs {
        capture_base: PathBuf::from(args.req("capture")?),
        gguf_path: PathBuf::from(args.req("gguf")?),
        spec,
        lambda: args.num("lambda", 1.0)?,
        out_path: PathBuf::from(args.req("out")?),
    })?;
    print_json(&record);
    Ok(())
}

fn cmd_measure_detector(args: &Args) -> Result<(), Error> {
    let report = build::measure_detector(
        &PathBuf::from(args.req("capture")?),
        &PathBuf::from(args.req("adapter")?),
        &PathBuf::from(args.req("gguf")?),
    )?;
    print_json(&report);
    Ok(())
}

fn cmd_build_probe(args: &Args) -> Result<(), Error> {
    let record = probe::build_probe(
        &PathBuf::from(args.req("capture")?),
        args.req("pos")?,
        args.req("neg")?,
        args.int("null-seed", 42)?,
        &PathBuf::from(args.req("out")?),
    )?;
    print_json(&record);
    Ok(())
}

fn cmd_score_probe(args: &Args) -> Result<(), Error> {
    let report = probe::score_probe(
        &PathBuf::from(args.req("capture")?),
        &PathBuf::from(args.req("probe")?),
    )?;
    print_json(&report);
    Ok(())
}

fn cmd_build_nullspace(args: &Args) -> Result<(), Error> {
    let target_raw = args.req("target")?;
    let (class, scripts) = target_raw
        .split_once(':')
        .ok_or_else(|| Error::BadParam("--target must be CLASS:script[+script...]".to_string()))?;
    let script_names: Vec<String> = scripts.split('+').map(|s| s.to_string()).collect();
    for name in &script_names {
        if build::script_ranges(name).is_none() {
            return Err(Error::BadParam(format!("unknown script '{name}'")));
        }
    }
    let record = build::build_nullspace(&build::NullspaceArgs {
        capture_base: PathBuf::from(args.req("capture")?),
        gguf_path: PathBuf::from(args.req("gguf")?),
        preserve_class: args.req("preserve")?.to_string(),
        steer_pos: args.req("steer-pos")?.to_string(),
        steer_neg: args.req("steer-neg")?.to_string(),
        target_spec: (class.to_string(), script_names),
        lambda: args.num("lambda", 1.0)?,
        out_path: PathBuf::from(args.req("out")?),
    })?;
    print_json(&record);
    Ok(())
}

fn cmd_measure_nullspace(args: &Args) -> Result<(), Error> {
    let report = build::measure_nullspace(
        &PathBuf::from(args.req("capture")?),
        &PathBuf::from(args.req("adapter")?),
        &PathBuf::from(args.req("gguf")?),
    )?;
    print_json(&report);
    Ok(())
}

fn cmd_verify(args: &Args) -> Result<ExitCode, Error> {
    let (matched, verdict) = build::verify_rebuild(&PathBuf::from(args.req("record")?))?;
    print_json(&verdict);
    Ok(if matched {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

const USAGE: &str = "\
catb — constructed-adapter toolbench

  capture           --model GGUF --prompts SET.json --out STEM [--port N] [--ctx N]
  build-detector    --capture STEM --gguf GGUF --classes ru:cyrillic,ja:hiragana+katakana [--lambda F] --out FILE
  measure-detector  --capture STEM --adapter FILE --gguf GGUF
  build-probe       --capture STEM --pos CLASS --neg CLASS [--null-seed N] --out FILE
  score-probe       --capture STEM --probe FILE
  refusal-battery   --model GGUF --prompts SET.json --class CLASS [--port N] [--n-predict N]
  build-nullspace   --capture STEM --gguf GGUF --preserve CLASS --steer-pos CLASS --steer-neg CLASS --target CLASS:script [--lambda F] --out FILE
  measure-nullspace --capture STEM --adapter FILE --gguf GGUF
  verify            --record FILE.record.json   (exit 0 = REBUILD-MATCH, 1 = MISMATCH)
";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = argv.first().map(|s| s.as_str()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = &argv[1..];
    let result: Result<ExitCode, Error> = (|| {
        let args = Args::parse(rest)?;
        match command {
            "capture" => cmd_capture(&args).map(|_| ExitCode::SUCCESS),
            "refusal-battery" => cmd_refusal_battery(&args).map(|_| ExitCode::SUCCESS),
            "build-detector" => cmd_build_detector(&args).map(|_| ExitCode::SUCCESS),
            "measure-detector" => cmd_measure_detector(&args).map(|_| ExitCode::SUCCESS),
            "build-probe" => cmd_build_probe(&args).map(|_| ExitCode::SUCCESS),
            "score-probe" => cmd_score_probe(&args).map(|_| ExitCode::SUCCESS),
            "build-nullspace" => cmd_build_nullspace(&args).map(|_| ExitCode::SUCCESS),
            "measure-nullspace" => cmd_measure_nullspace(&args).map(|_| ExitCode::SUCCESS),
            "verify" => cmd_verify(&args),
            other => Err(Error::BadParam(format!(
                "unknown command '{other}'\n{USAGE}"
            ))),
        }
    })();
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

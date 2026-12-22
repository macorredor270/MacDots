//! fmt-code — formatea un archivo en el sitio.
//!
//! Se formatea una copia y solo se sobrescribe el original si el formateador
//! termina bien. Así un error de sintaxis nunca deja el archivo a medias.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::util;

enum Kind {
    InPlace,
    Xml,
    Lint,
}

struct Tool {
    program: &'static str,
    args: &'static [&'static str],
    ext: &'static str,
    kind: Kind,
}

fn plan(lang: &str) -> Option<Tool> {
    let (program, args, ext, kind) = match lang {
        "py" | "pyi" | "python" => ("ruff", &["format", "--quiet"][..], "py", Kind::InPlace),
        "js" | "jsx" | "mjs" | "cjs" | "javascript" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "js",
            Kind::InPlace,
        ),
        "ts" | "tsx" | "mts" | "cts" | "typescript" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "ts",
            Kind::InPlace,
        ),
        "json" | "jsonc" | "json5" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "json",
            Kind::InPlace,
        ),
        "css" | "scss" | "less" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "css",
            Kind::InPlace,
        ),
        "html" | "htm" | "vue" | "svelte" | "astro" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "html",
            Kind::InPlace,
        ),
        "md" | "markdown" | "mdx" => (
            "prettier",
            &[
                "--write",
                "--log-level",
                "silent",
                "--prose-wrap",
                "preserve",
            ][..],
            "md",
            Kind::InPlace,
        ),
        "yaml" | "yml" => ("yamlfmt", &[][..], "yaml", Kind::InPlace),
        "graphql" | "gql" => (
            "prettier",
            &["--write", "--log-level", "silent"][..],
            "graphql",
            Kind::InPlace,
        ),
        "sh" | "bash" | "ksh" => ("shfmt", &["-w", "-i", "2", "-ci"][..], "sh", Kind::InPlace),
        "rs" | "rust" => ("rustfmt", &["--edition", "2021"][..], "rs", Kind::InPlace),
        "go" | "golang" => ("gofmt", &["-w"][..], "go", Kind::InPlace),
        "c" | "h" => (
            "clang-format",
            &["-i", "--style=LLVM"][..],
            "c",
            Kind::InPlace,
        ),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "c++" => (
            "clang-format",
            &["-i", "--style=LLVM"][..],
            "cpp",
            Kind::InPlace,
        ),
        "java" => (
            "clang-format",
            &["-i", "--style=Google"][..],
            "java",
            Kind::InPlace,
        ),
        "cs" | "csharp" => (
            "clang-format",
            &["-i", "--style=Microsoft"][..],
            "cs",
            Kind::InPlace,
        ),
        "m" | "mm" | "objc" => (
            "clang-format",
            &["-i", "--style=LLVM"][..],
            "m",
            Kind::InPlace,
        ),
        "proto" => (
            "clang-format",
            &["-i", "--style=Google"][..],
            "proto",
            Kind::InPlace,
        ),
        "lua" => ("stylua", &[][..], "lua", Kind::InPlace),
        "toml" => ("taplo", &["format"][..], "toml", Kind::InPlace),
        "ex" | "exs" | "elixir" => ("mix", &["format"][..], "exs", Kind::InPlace),
        "xml" | "svg" | "xsl" | "xslt" => ("xmllint", &["--format"][..], "xml", Kind::Xml),
        "php" => ("php", &["-l"][..], "php", Kind::Lint),
        _ => return None,
    };
    Some(Tool {
        program,
        args,
        ext,
        kind,
    })
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut lang = String::new();
    let file: &str;
    if args.first().map(String::as_str) == Some("--lang") {
        lang = args
            .get(1)
            .ok_or_else(|| "fmt-code: falta el lenguaje".to_string())?
            .to_lowercase();
        file = args
            .get(2)
            .ok_or_else(|| "uso: fmt-code [--lang EXT] ARCHIVO".to_string())?;
    } else {
        file = args
            .first()
            .ok_or_else(|| "uso: fmt-code [--lang EXT] ARCHIVO".to_string())?;
    }

    let path = Path::new(file);
    if !path.is_file() {
        return Err(format!("no existe {}", path.display()));
    }
    if lang.is_empty() {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        lang = match name.rsplit_once('.') {
            Some((_, ext)) => ext.to_lowercase(),
            None => name.to_lowercase(),
        };
    }
    let tool = plan(&lang).ok_or_else(|| format!("sin formateador para '{lang}'"))?;
    if !util::has(tool.program) {
        return Err(format!("falta '{}' (instálalo con pacman)", tool.program));
    }

    match tool.kind {
        Kind::Lint => {
            let status = Command::new(tool.program)
                .args(tool.args)
                .arg(path)
                .status()
                .map_err(|e| format!("no pude ejecutar {}: {e}", tool.program))?;
            if status.success() {
                Ok(())
            } else {
                Err("el archivo tiene errores de sintaxis".to_string())
            }
        }
        Kind::Xml => {
            let out = Command::new(tool.program)
                .args(tool.args)
                .arg(path)
                .output()
                .map_err(|e| format!("no pude ejecutar {}: {e}", tool.program))?;
            if !out.status.success() {
                return Err("error de sintaxis, archivo sin cambios".to_string());
            }
            fs::write(path, &out.stdout)
                .map_err(|e| format!("no pude escribir {}: {e}", path.display()))
        }
        Kind::InPlace => {
            let tmp = temp_path(tool.ext);
            fs::copy(path, &tmp).map_err(|e| format!("no pude copiar {}: {e}", path.display()))?;
            let status = Command::new(tool.program)
                .args(tool.args)
                .arg(&tmp)
                .status()
                .map_err(|e| {
                    let _ = fs::remove_file(&tmp);
                    format!("no pude ejecutar {}: {e}", tool.program)
                })?;
            if !status.success() {
                let _ = fs::remove_file(&tmp);
                return Err("error de sintaxis, archivo sin cambios".to_string());
            }
            let result = fs::copy(&tmp, path)
                .map(|_| ())
                .map_err(|e| format!("no pude escribir {}: {e}", path.display()));
            let _ = fs::remove_file(&tmp);
            result
        }
    }
}

fn temp_path(ext: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("fmt-code-{}-{nanos}.{ext}", std::process::id()))
}

#[allow(dead_code)]
fn _silence(_: Stdio) {}

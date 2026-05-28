use clap::Parser;
use ignore::WalkBuilder;
use std::fs;
use std::path::Path;
use anyhow::Result;

#[derive(Parser)]
#[command(name = "all", version, about)]
struct CLI {
  #[arg(short, long)]
  except: Vec<String>,

  #[arg(long, default_value_t = false)]
  hidden: bool,

  #[arg(long, default_value_t = false)]
  gitignore: bool,
}

fn main() -> Result<()> {
  let cli = CLI::parse();
  
  let mut builder = WalkBuilder::new(".");

  builder.hidden(!cli.hidden);

  if cli.gitignore {
    builder.git_ignore(true);
    builder.git_global(false);
    builder.git_exclude(false);
  } else {
    builder.git_ignore(false);
  }

  for entry in builder.build() {
    let entry = entry?;
    let path = entry.path();

    if !path.is_file() {
      continue;
    }

    if should_exclude(path, &cli.except) {
      continue;
    }

    println!("--- File: {}", path.display());
    let content = fs::read_to_string(path)?;
    println!("{}", content);
  }

  Ok(())
}

fn should_exclude(path: &Path, patterns: &[String]) -> bool {
  let path_str = path.to_string_lossy();

  for pattern in patterns {
    if path_str.contains(pattern) {
      return true;
    }

    if let Some(file_name) = path.file_name().and_then(|n|n.to_str()) {
      if file_name == pattern {
        return true;
      }
    }

    if pattern.contains('*') {
      let pattern_regex = pattern.replace("*", ".*");
      if let Ok(re) = regex::Regex::new(&format!("^{}$", pattern_regex)) {
        if re.is_match(&path_str) {
          return true;
        }
      }
    }
  }

  false
}

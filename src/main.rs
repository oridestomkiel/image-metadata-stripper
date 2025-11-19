mod stripper;

use anyhow::{Context, Result};
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(
    name = "image-metadata-stripper",
    version = "0.1.0",
    author = "Your Name",
    about = "Remove EXIF and metadata from images"
)]
struct Args {
    /// Input file or directory
    #[arg(short, long)]
    input: PathBuf,

    /// Output directory (if not specified, overwrites input)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Process directories recursively
    #[arg(short, long, default_value = "false")]
    recursive: bool,

    /// Preserve original files (create backup with .original extension)
    #[arg(short, long, default_value = "false")]
    preserve: bool,

    /// Verbose output
    #[arg(short, long, default_value = "false")]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Validate input path exists
    if !args.input.exists() {
        anyhow::bail!("Input path does not exist: {:?}", args.input);
    }

    // Collect files to process
    let files = collect_files(&args)?;

    if files.is_empty() {
        println!("No supported image files found.");
        return Ok(());
    }

    println!("Found {} image(s) to process.", files.len());

    // Setup progress bar
    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
            .progress_chars("#>-"),
    );

    let mut success_count = 0;
    let mut error_count = 0;

    // Process each file
    for file_path in &files {
        let output_path = determine_output_path(file_path, &args)?;

        if args.verbose {
            pb.println(format!("Processing: {:?}", file_path));
        }

        match process_image(file_path, &output_path, &args) {
            Ok(_) => {
                success_count += 1;
                if args.verbose {
                    pb.println(format!("  Success: {:?}", output_path));
                }
            }
            Err(e) => {
                error_count += 1;
                pb.println(format!("  Error processing {:?}: {}", file_path, e));
            }
        }

        pb.inc(1);
    }

    pb.finish_with_message("Done!");

    println!("\nResults:");
    println!("  Successfully processed: {}", success_count);
    println!("  Errors: {}", error_count);

    Ok(())
}

fn collect_files(args: &Args) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    if args.input.is_file() {
        if is_supported_image(&args.input) {
            files.push(args.input.clone());
        }
    } else if args.input.is_dir() {
        let walker = if args.recursive {
            WalkDir::new(&args.input)
        } else {
            WalkDir::new(&args.input).max_depth(1)
        };

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let path = entry.path();
                if is_supported_image(path) {
                    files.push(path.to_path_buf());
                }
            }
        }
    }

    Ok(files)
}

fn is_supported_image(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let ext = ext.to_string_lossy().to_lowercase();
        matches!(ext.as_str(), "jpg" | "jpeg" | "png")
    } else {
        false
    }
}

fn determine_output_path(input_path: &Path, args: &Args) -> Result<PathBuf> {
    if let Some(output_dir) = &args.output {
        // Create output directory if it doesn't exist
        std::fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        // Use the same filename in the output directory
        let filename = input_path
            .file_name()
            .context("Failed to get filename")?;
        Ok(output_dir.join(filename))
    } else {
        // Overwrite original file (or preserve if --preserve flag is set)
        Ok(input_path.to_path_buf())
    }
}

fn process_image(input_path: &Path, output_path: &Path, args: &Args) -> Result<()> {
    // Create backup if preserve flag is set
    if args.preserve && input_path == output_path {
        let backup_path = input_path.with_extension(
            format!(
                "{}.original",
                input_path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
            )
        );
        std::fs::copy(input_path, backup_path)
            .context("Failed to create backup")?;
    }

    // Strip metadata based on file type
    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "jpg" | "jpeg" => stripper::strip_jpeg_metadata(input_path, output_path)?,
        "png" => stripper::strip_png_metadata(input_path, output_path)?,
        _ => anyhow::bail!("Unsupported file format: {}", ext),
    }

    Ok(())
}

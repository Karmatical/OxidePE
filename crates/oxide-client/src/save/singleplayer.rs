//! Singleplayer world folders. Worlds run natively in the game (`local_world`), or on a
//! user-supplied vanilla server over loopback when one is configured.
use anyhow::{Context, Result, bail, ensure};
use std::{
    io::Write,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};
use web_time::{Duration, Instant};
#[derive(Clone, Debug)]
pub struct World {
    pub path: PathBuf,
    pub name: String,
    pub seed: String,
}
pub fn worlds_root() -> PathBuf {
    crate::settings::root().join("saves")
}
/// The world folder's name and seed. Worlds saved before the rename to Oxide keep theirs in
/// `hydra-world.json`.
fn world_metadata(world: &Path) -> PathBuf {
    let (path, legacy) = (
        world.join("oxide-world.json"),
        world.join("hydra-world.json"),
    );
    if !crate::fs::is_file(&path) && crate::fs::is_file(&legacy) {
        legacy
    } else {
        path
    }
}
pub fn list(root: &Path) -> Result<Vec<World>> {
    crate::fs::create_dir_all(root)?;
    let mut worlds = Vec::new();
    for entry in crate::fs::read_dir(root)?.flatten() {
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        // An import still copying, or one that a build from before the rename left unfinished.
        if [".oxide-importing", ".hydra-importing"]
            .iter()
            .any(|marker| crate::fs::exists(&path.join(marker)))
        {
            continue;
        }
        if regular_metadata(&path).is_err() {
            continue;
        }
        if let Ok(text) = crate::fs::read_to_string(world_metadata(&path))
            && let Ok(meta) = serde_json::from_str::<serde_json::Value>(&text)
        {
            worlds.push(World {
                path,
                name: meta["name"].as_str().unwrap_or("World").into(),
                seed: meta["seed"].as_str().unwrap_or("").into(),
            });
        } else if let Ok((name, seed)) = java_world_info(&path) {
            worlds.push(World { path, name, seed });
        }
    }
    worlds.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));
    Ok(worlds)
}
/// GuiCreateWorld.func_22129_j: the folder a world of this name is saved in. The characters a
/// file name can't hold become underscores, and a taken name grows dashes.
pub fn folder_name(root: &Path, name: &str) -> String {
    let mut folder: String = name
        .trim()
        .chars()
        .map(|c| {
            if "/\n\r\t\0\u{c}`?*\\<>|\":".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    // Not Beta: a name of dots alone would be the saves folder itself, or the one above it.
    if folder.trim_end_matches(['.', ' ']).is_empty() {
        folder = "World".into();
    }
    while crate::fs::exists(&root.join(&folder)) {
        folder.push('-');
    }
    folder
}
pub fn create(root: &Path, name: &str, seed: &str) -> Result<World> {
    ensure!(!name.is_empty(), "Enter a world name");
    crate::fs::create_dir_all(root)?;
    let path = root.join(folder_name(root, name));
    crate::fs::create_dir(&path)?;
    let world = World {
        path,
        name: name.chars().take(32).collect(),
        seed: seed.into(),
    };
    crate::fs::safe_write(
        &world.path.join("oxide-world.json"),
        &serde_json::to_vec_pretty(&serde_json::json!({"name":world.name,"seed":world.seed}))?,
    )?;
    Ok(world)
}

fn validate(root: &Path, world: &World) -> Result<PathBuf> {
    ensure!(
        regular_metadata(&world.path)?.is_dir(),
        "World is not a directory"
    );
    let path = crate::fs::canonical(&world.path)?;
    ensure!(
        path.parent() == Some(crate::fs::canonical(root)?.as_path()),
        "World is outside the save folder"
    );
    ensure!(
        crate::fs::is_file(&world_metadata(&path)) || java_world_info(&path).is_ok(),
        "Missing compatible world metadata"
    );
    Ok(path)
}
/// ISaveFormat.func_22170_a: the world's new name, in its metadata and level.dat's LevelName.
pub fn rename(root: &Path, world: &World, name: &str) -> Result<()> {
    let path = validate(root, world)?;
    crate::fs::safe_write(
        &world_metadata(&path),
        &serde_json::to_vec_pretty(&serde_json::json!({"name":name,"seed":world.seed}))?,
    )?;
    let dir = level_dir(world);
    let level = if crate::fs::is_file(&dir.join("level.dat")) {
        dir.join("level.dat")
    } else {
        dir.join("level.dat_old")
    };
    if crate::fs::is_file(&level) {
        let mut data = crate::nbt::read_gzip(&crate::fs::read(&level)?)?;
        if let Some(tag) = data.compound_mut("Data") {
            tag.set("LevelName", crate::nbt::Tag::String(name.into()));
        }
        crate::fs::safe_write(&level, &crate::nbt::write_gzip(&data)?)?;
    }
    Ok(())

}
/// What GuiSelectWorld shows of a world: when it was last played, in milliseconds, and the
/// bytes its region files take (which is what Beta's SizeOnDisk adds up).
pub fn details(world: &World) -> (i64, u64) {
    let level = level_dir(world);
    let played = crate::fs::read(level.join("level.dat"))
        .ok()
        .and_then(|bytes| crate::nbt::read_gzip(&bytes).ok())
        .and_then(|root| root.compound("Data").map(|data| data.long("LastPlayed")))
        .unwrap_or(0);
    let size = [level.join("region"), level.join("DIM-1").join("region")]
        .iter()
        .filter_map(|dir| crate::fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| entry.metadata().ok())
        .map(|file| file.len())
        .sum();
    (played, size)
}
pub fn delete(root: &Path, world: &World) -> Result<()> {
    crate::fs::remove_dir_all(validate(root, world)?).context("Deleting world")
}
/// The Beta level folder inside a world folder, `world` as the vanilla server names it.
pub fn level_dir(world: &World) -> PathBuf {
    if crate::fs::is_file(&world.path.join("level.dat"))
        || crate::fs::is_file(&world.path.join("level.dat_old"))
    {
        world.path.clone()
    } else {
        world.path.join("world")
    }
}

fn java_world_info(path: &Path) -> Result<(String, String)> {
    let read = |name| -> Result<crate::nbt::Tag> {
        let root = crate::nbt::read_gzip(&crate::fs::read(path.join(name))?)?;
        ensure!(
            root.compound("Data").is_some(),
            "World has no Data compound"
        );
        Ok(root)
    };
    let root = read("level.dat").or_else(|_| read("level.dat_old"))?;
    let data = root.compound("Data").unwrap();
    ensure!(
        data.int("version") == 19132,
        "Only Beta McRegion worlds are supported; convert Alpha worlds in Java Beta 1.7.3 first. Modern Anvil worlds cannot be imported."
    );
    let name = match data.get("LevelName") {
        Some(crate::nbt::Tag::String(name)) if !name.is_empty() => name.clone(),
        _ => path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
    };
    Ok((name, data.long("RandomSeed").to_string()))
}

fn regular_metadata(path: &Path) -> Result<crate::fs::Metadata> {
    let meta = crate::fs::symlink_metadata(path)?;
    ensure!(
        !meta.file_type().is_symlink(),
        "Import does not follow symbolic links"
    );
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "Import does not follow reparse points"
        );
    }
    Ok(meta)
}

/// A modal native folder picker runs on the import worker, keeping Oxide responsive.
pub fn choose_world_folder() -> Result<Option<PathBuf>> {
    #[cfg(windows)]
    let output = {
        use std::os::windows::process::CommandExt;
        Command::new("powershell.exe").args(["-NoProfile","-STA","-Command",r#"
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
Add-Type -AssemblyName System.Windows.Forms
$picker = New-Object System.Windows.Forms.FolderBrowserDialog
$picker.Description = 'Import a Java Beta world: select the folder containing level.dat'
$picker.ShowNewFolderButton = $false
try { if ($picker.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { [Console]::Write($picker.SelectedPath) } }
finally { $picker.Dispose() }
"#]).creation_flags(0x08000000).output().context("Opening world folder picker")?
    };
    #[cfg(target_os = "macos")]
    let output = Command::new("osascript")
        .args([
            "-e",
            r#"try
return POSIX path of (choose folder with prompt "Select a Java Beta world folder")
on error number -128
return ""
end try"#,
        ])
        .output()
        .context("Opening world folder picker")?;
    #[cfg(all(unix, not(target_os = "macos")))]
    let output = {
        let result = Command::new("zenity")
            .args([
                "--file-selection",
                "--directory",
                "--title=Import Java Beta world",
            ])
            .output();
        match result {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Command::new("kdialog")
                .args([
                    "--getexistingdirectory",
                    ".",
                    "--title",
                    "Import Java Beta world",
                ])
                .output()
                .context("Install zenity or kdialog to choose a folder")?,
            result => result.context("Opening world folder picker")?,
        }
    };
    #[cfg(not(any(windows, unix)))]
    anyhow::bail!("Folder picker is unsupported on this platform; use --import-world");
    #[cfg(any(windows, unix))]
    {
        if output.status.code() == Some(1) && cfg!(all(unix, not(target_os = "macos"))) {
            return Ok(None);
        }
        ensure!(
            output.status.success(),
            "Folder picker failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let selected = String::from_utf8(output.stdout).context("Reading selected folder")?;
        let selected = selected.trim_end_matches(['\r', '\n']);
        Ok((!selected.is_empty()).then(|| PathBuf::from(selected)))
    }
}

/// Copies a Java Beta save; opening the copy never changes the original installation.
pub fn import_world(root: &Path, source: &Path) -> Result<World> {
    ensure!(
        regular_metadata(source)?.is_dir(),
        "Drop a Beta world folder containing level.dat"
    );
    let source = source.canonicalize()?;
    let (name, seed) = java_world_info(&source)?;
    let mut ancestor = std::path::absolute(root)?;
    let mut missing = Vec::new();
    while !ancestor.exists() {
        missing.push(
            ancestor
                .file_name()
                .context("Invalid saves destination")?
                .to_os_string(),
        );
        ancestor = ancestor
            .parent()
            .context("Invalid saves destination")?
            .to_path_buf();
    }
    let mut root = ancestor.canonicalize()?;
    for part in missing.into_iter().rev() {
        root.push(part);
    }
    ensure!(
        !root.starts_with(&source),
        "The saves destination cannot be inside the source world"
    );
    crate::fs::create_dir_all(&root)?;
    let world = create(&root, &name, &seed)?;
    fn copy_tree(source: &Path, target: &Path) -> Result<()> {
        crate::fs::create_dir(target)?;
        for entry in crate::fs::read_dir(source)? {
            let entry = entry?;
            if entry.file_name() == "session.lock" {
                continue;
            }
            let meta = regular_metadata(&entry.path())?;
            let dest = target.join(entry.file_name());
            if meta.is_dir() {
                copy_tree(&entry.path(), &dest)?;
            } else {
                ensure!(meta.is_file(), "World contains a non-regular file");
                crate::fs::copy(entry.path(), dest)?;
            }
        }
        Ok(())
    }
    let complete = (|| -> Result<()> {
        crate::fs::write(world.path.join(".oxide-importing"), [])?;
        copy_tree(&source, &world.path.join("world"))?;
        crate::fs::remove_file(world.path.join(".oxide-importing"))?;
        Ok(())
    })();
    if let Err(error) = complete {
        // Only the newly created direct child of the canonical saves root is removed.
        if world.path.parent() == Some(root.as_path()) {
            let _ = crate::fs::remove_dir_all(&world.path);
        }
        return Err(error.context("Importing Java world"));
    }
    Ok(world)
}
/// Write one world folder as a ZIP (the format the Export World button saves
/// and the Import World button reads). Region files are already compressed, so
/// ordinary deflate is fine; session locks and import markers stay out.
pub fn export_world_zip(root: &Path, world: &World, destination: &Path) -> Result<()> {
    let dir = validate(root, world)?;
    if let Some(parent) = destination.parent() {
        crate::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(destination)
        .with_context(|| format!("Creating {}", destination.display()))?;
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    fn add_tree(
        writer: &mut zip::ZipWriter<std::fs::File>,
        base: &Path,
        dir: &Path,
        options: zip::write::SimpleFileOptions,
    ) -> Result<()> {
        let mut entries: Vec<_> = crate::fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name();
            if matches!(
                name.to_str(),
                Some("session.lock" | ".oxide-importing" | ".hydra-importing" | "oxide-server.log")
            ) {
                continue;
            }
            let path = entry.path();
            let meta = regular_metadata(&path)?;
            let relative = path.strip_prefix(base)?;
            let zip_name = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if meta.is_dir() {
                writer.add_directory(format!("{zip_name}/"), options)?;
                add_tree(writer, base, &path, options)?;
            } else {
                ensure!(meta.is_file(), "World contains a non-regular file");
                writer.start_file(zip_name, options)?;
                let mut source = std::fs::File::open(&path)?;
                std::io::copy(&mut source, writer)?;
            }
        }
        Ok(())
    }
    add_tree(&mut writer, &dir, &dir, options)?;
    writer.finish().context("Finishing world ZIP")?;
    Ok(())
}

/// A filename the save picker suggests for an exported world.
pub fn export_file_name(world: &World) -> String {
    let mut base: String = world
        .name
        .trim()
        .chars()
        .map(|c| {
            if "/\\\n\r\t\0`?*\\<>|\":".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    if base.trim_matches(['.', ' ']).is_empty() {
        base = "World".into();
    }
    format!("{base}.zip")
}

/// Find the level folder inside an extracted world ZIP: either the root has
/// level.dat, it has a `world/` subfolder, or one of its child folders does.
fn locate_world_folder(dir: &Path, depth: usize) -> Option<(PathBuf, PathBuf)> {
    let has_level = |path: &Path| {
        crate::fs::is_file(&path.join("level.dat")) || crate::fs::is_file(&path.join("level.dat_old"))
    };
    if has_level(dir) {
        return Some((dir.to_path_buf(), dir.to_path_buf()));
    }
    let nested = dir.join("world");
    if has_level(&nested) {
        return Some((dir.to_path_buf(), nested));
    }
    if depth == 0 {
        return None;
    }
    let mut children: Vec<_> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect();
    children.sort();
    for child in children {
        if let Some(found) = locate_world_folder(&child, depth - 1) {
            return Some(found);
        }
    }
    None
}

/// Import a world ZIP: extracts safely into the saves folder, then installs it
/// as a new world like `import_world`. Accepts R12 exports (oxide-world.json +
/// world/level.dat) and zipped Beta 1.7.3 Java world folders.
pub fn import_world_zip(root: &Path, source: &Path) -> Result<World> {
    ensure!(regular_metadata(source)?.is_file(), "Choose a world ZIP file");
    let file = std::fs::File::open(source).with_context(|| format!("Opening {}", source.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("The file is not a readable ZIP")?;
    ensure!(archive.len() <= 200_000, "The ZIP has too many files");
    crate::fs::create_dir_all(root)?;
    let staging = root.join(".oxide-unzip");
    if staging.exists() {
        crate::fs::remove_dir_all(&staging)?;
    }
    crate::fs::create_dir(&staging)?;
    let result = (|| -> Result<World> {
        let mut total = 0u64;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            ensure!(!entry.is_symlink(), "The ZIP contains a symbolic link");
            let relative = entry
                .enclosed_name()
                .context("The ZIP contains an unsafe path")?;
            let destination = staging.join(&relative);
            if entry.is_dir() {
                crate::fs::create_dir_all(&destination)?;
                continue;
            }
            ensure!(entry.is_file(), "The ZIP contains a non-regular file");
            total = total.saturating_add(entry.size());
            ensure!(total <= 8 * 1024 * 1024 * 1024, "The ZIP is too large to import");
            if let Some(parent) = destination.parent() {
                crate::fs::create_dir_all(parent)?;
            }
            let mut output = std::fs::File::create(&destination)?;
            std::io::copy(&mut entry, &mut output)?;
        }
        let (world_folder, level_root) =
            locate_world_folder(&staging, 2).context("The ZIP does not contain a Beta world (level.dat)")?;
        let (mut name, mut seed) = java_world_info(&level_root)?;
        let meta_file = [world_folder.join("oxide-world.json"), world_folder.join("hydra-world.json")]
            .into_iter()
            .find(|path| crate::fs::is_file(path));
        if let Some(meta_file) = meta_file
            && let Ok(text) = crate::fs::read_to_string(&meta_file)
            && let Ok(meta) = serde_json::from_str::<serde_json::Value>(&text)
        {
            if let Some(value) = meta["name"].as_str().filter(|value| !value.is_empty()) {
                name = value.to_owned();
            }
            if let Some(value) = meta["seed"].as_str() {
                seed = value.to_owned();
            }
        }
        let world = create(root, &name, &seed)?;
        fn copy_tree(source: &Path, target: &Path) -> Result<()> {
            crate::fs::create_dir(target)?;
            for entry in crate::fs::read_dir(source)? {
                let entry = entry?;
                if entry.file_name() == "session.lock" {
                    continue;
                }
                let meta = regular_metadata(&entry.path())?;
                let dest = target.join(entry.file_name());
                if meta.is_dir() {
                    copy_tree(&entry.path(), &dest)?;
                } else {
                    ensure!(meta.is_file(), "World contains a non-regular file");
                    crate::fs::copy(entry.path(), dest)?;
                }
            }
            Ok(())
        }
        let complete = (|| -> Result<()> {
            crate::fs::write(world.path.join(".oxide-importing"), [])?;
            copy_tree(&level_root, &world.path.join("world"))?;
            crate::fs::remove_file(world.path.join(".oxide-importing"))?;
            Ok(())
        })();
        if let Err(error) = complete {
            if world.path.parent() == Some(root) {
                let _ = crate::fs::remove_dir_all(&world.path);
            }
            return Err(error.context("Importing world ZIP"));
        }
        Ok(world)
    })();
    let _ = crate::fs::remove_dir_all(&staging);
    result
}

/// A vanilla server JAR to run worlds on instead, when one is configured.
pub fn server_jar(explicit: Option<&Path>) -> Result<Option<PathBuf>> {
    let configured =
        crate::fs::read_to_string(crate::settings::root().join("singleplayer-server.txt"))
            .ok()
            .map(|v| PathBuf::from(v.trim()));
    let path = explicit
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("OXIDE_BETA_SERVER").map(PathBuf::from))
        .or(configured)
        .or_else(|| {
            [
                crate::settings::root().join("server/b1.7.3.jar"),
                crate::settings::root().join("vanilla-server.jar"),
            ]
            .into_iter()
            .find(|p| p.is_file())
        });
    let Some(path) = path else { return Ok(None) };
    ensure!(
        path.is_file(),
        "Singleplayer server JAR not found: {}",
        path.display()
    );
    path.canonicalize().context("Opening server JAR").map(Some)
}
pub struct LocalServer {
    child: Child,
    input: Option<ChildStdin>,
    pub address: String,
    pub world: World,
    pub difficulty: u8,
    paused: bool,
}
impl LocalServer {
    pub fn start(
        root: &Path,
        world: &World,
        jar: &Path,
        difficulty: u8,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let dir = validate(root, world)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        drop(listener);
        // Names and seeds are metadata, never paths or shell text. Escape Java property syntax.
        let seed = world.seed.replace('\\', "\\\\").replace(['\n', '\r'], "");
        let level_name = if level_dir(world) == dir {
            "."
        } else {
            "world"
        };
        crate::fs::safe_write(
            &dir.join("server.properties"),
            format!(
                "server-ip=127.0.0.1\nserver-port={port}\nonline-mode=false\nlevel-name={level_name}\nlevel-seed={seed}\nallow-flight=true\nview-distance=10\nspawn-monsters={}\nspawn-animals=true\ndifficulty={difficulty}\npvp=false\nmax-players=1\n",
                difficulty > 0
            ).as_bytes(),
        )?;
        let log = match std::fs::File::create(dir.join("oxide-server.log")) {
            Ok(f) => f,
            Err(e) => {
                // On Android read-only FS, try the internal data dir
                #[cfg(target_os = "android")]
                {
                    if let Some(app_data) = crate::fs::android::internal_data_path() {
                        let fallback = app_data.join("oxide-server.log");
                        if let Some(parent) = fallback.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        std::fs::File::create(&fallback).unwrap_or_else(|_| {
                            // Last resort: /dev/null equivalent
                            std::fs::File::create("/dev/null").unwrap()
                        })
                    } else {
                        return Err(e.into());
                    }
                }
                #[cfg(not(target_os = "android"))]
                {
                    return Err(e.into());
                }
            }
        };
        let mut child = Command::new("java")
            .args(["-Xms128M", "-Xmx1024M", "-jar"])
            .arg(jar)
            .arg("nogui")
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()
            .context("Starting Java for singleplayer")?;
        let input = child.stdin.take();
        let mut server = Self {
            child,
            input,
            address: format!("127.0.0.1:{port}"),
            world: world.clone(),
            difficulty,
            paused: false,
        };
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            ensure!(!cancel.load(Ordering::Relaxed), "World loading cancelled");
            if let Some(status) = server.child.try_wait()? {
                bail!(
                    "Local server exited ({status}). See {}",
                    dir.join("oxide-server.log").display()
                );
            }
            let log = std::fs::read_to_string(dir.join("oxide-server.log")).unwrap_or_default();
            if log
                .lines()
                .any(|l| l.contains("Done (") || l.contains("Done!"))
            {
                return Ok(server);
            }
            ensure!(
                Instant::now() < deadline,
                "World loading timed out. See {}",
                dir.join("oxide-server.log").display()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    pub fn set_paused(&mut self, paused: bool) -> Result<()> {
        if self.paused == paused {
            return Ok(());
        }
        pause_process(&self.child, paused)?;
        self.paused = paused;
        Ok(())
    }
    pub fn check(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            bail!("Local server exited ({status}); see oxide-server.log in the world folder");
        }
        Ok(())
    }
    pub fn stop(&mut self) -> Result<()> {
        self.set_paused(false)?;
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        if let Some(mut input) = self.input.take() {
            writeln!(input, "stop")?;
            input.flush()?;
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        while self.child.try_wait()?.is_none() {
            ensure!(
                Instant::now() < deadline,
                "Local server is still saving. See {}",
                self.world.path.join("oxide-server.log").display()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }
}
impl Drop for LocalServer {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            eprintln!("Singleplayer shutdown: {error:#}");
        }
    }
}
#[cfg(unix)]
fn pause_process(child: &Child, paused: bool) -> Result<()> {
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    #[cfg(target_os = "linux")]
    let signal = if paused { 19 } else { 18 };
    #[cfg(not(target_os = "linux"))]
    let signal = if paused { 17 } else { 19 };
    // The owned, unreaped Child ID cannot be reused while this handle is alive.
    ensure!(
        unsafe { kill(child.id() as i32, signal) } == 0,
        "Cannot pause/resume local server: {}",
        std::io::Error::last_os_error()
    );
    Ok(())
}
#[cfg(windows)]
fn pause_process(child: &Child, paused: bool) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSuspendProcess(handle: *mut std::ffi::c_void) -> i32;
        fn NtResumeProcess(handle: *mut std::ffi::c_void) -> i32;
    }
    // Handle belongs to the owned local Java child, never an external server.
    let status = unsafe {
        if paused {
            NtSuspendProcess(child.as_raw_handle())
        } else {
            NtResumeProcess(child.as_raw_handle())
        }
    };
    ensure!(status >= 0, "Cannot pause/resume local server ({status})");
    Ok(())
}
#[cfg(not(any(unix, windows)))]
fn pause_process(_: &Child, _: bool) -> Result<()> {
    bail!("Singleplayer pause is unsupported on this platform")
}
#[cfg(test)]
mod tests;

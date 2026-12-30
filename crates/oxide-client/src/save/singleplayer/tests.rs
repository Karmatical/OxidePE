use super::*;
#[test]
fn java_save_import() -> Result<()> {
    use crate::nbt::{self, Tag};
    let root = std::env::temp_dir().join(format!("oxide-import-test-{}", std::process::id()));
    let source = root.join("java");
    let saves = root.join("saves");
    crate::world_save::create(&source, "Java Beta", -173)?;
    let mut level = nbt::read_gzip(&std::fs::read(source.join("level.dat"))?)?;
    level.compound_mut("Data").unwrap().set(
        "Player",
        Tag::Compound(vec![
            (
                "Pos".into(),
                Tag::List(
                    6,
                    vec![Tag::Double(3.5), Tag::Double(65.62), Tag::Double(-8.5)],
                ),
            ),
            (
                "Rotation".into(),
                Tag::List(5, vec![Tag::Float(45.), Tag::Float(10.)]),
            ),
            ("Health".into(), Tag::Short(17)),
        ]),
    );
    std::fs::write(source.join("level.dat"), nbt::write_gzip(&level)?)?;
    {
        let mut save = crate::world_save::Save::open(&source)?;
        let mut chunk = crate::chunk::Chunk::new();
        std::sync::Arc::make_mut(&mut chunk).set_block(
            glam::IVec3::new(1, 64, 2),
            crate::block::DIAMOND_BLOCK,
            0,
        );
        save.save_chunk((-1, 2), &chunk, &Tag::Compound(vec![]), &[], 0)?;
    }
    let original = std::fs::read(source.join("level.dat"))?;
    let lock = std::fs::read(source.join("session.lock"))?;
    let region = crate::region_file::path(&source, (-1, 2));
    std::fs::create_dir_all(source.join("DIM-1/region"))?;
    std::fs::copy(
        &region,
        source
            .join("DIM-1/region")
            .join(region.file_name().unwrap()),
    )?;
    let imported = import_world(&saves, &source)?;
    assert_eq!(imported.name, "Java Beta");
    assert_eq!(imported.seed, "-173");
    assert_eq!(std::fs::read(source.join("level.dat"))?, original);
    assert_eq!(std::fs::read(source.join("session.lock"))?, lock);
    assert!(!level_dir(&imported).join("session.lock").exists());
    assert_eq!(
        std::fs::read(
            level_dir(&imported)
                .join("DIM-1/region")
                .join(region.file_name().unwrap())
        )?,
        std::fs::read(&region)?
    );
    let mut save = crate::world_save::Save::open(&level_dir(&imported))?;
    assert_eq!(save.seed(), -173);
    assert_eq!(save.load_player()?.unwrap().health, 17);
    assert!(save.load_chunk((-1, 2))?.is_some());
    drop(save);
    assert_eq!(std::fs::read(source.join("session.lock"))?, lock);
    let second = import_world(&saves, &source)?;
    assert_ne!(second.path, imported.path);
    std::fs::write(imported.path.join(".oxide-importing"), [])?;
    assert_eq!(list(&saves)?.len(), 1);
    std::fs::remove_file(imported.path.join(".oxide-importing"))?;
    let direct = saves.join("Direct Java");
    std::fs::create_dir_all(&direct)?;
    std::fs::write(direct.join("level.dat_old"), &original)?;
    let worlds = list(&saves)?;
    assert_eq!(worlds.len(), 3);
    let world = worlds.iter().find(|w| w.path == direct).unwrap();
    assert_eq!(level_dir(world), direct);
    rename(&saves, world, "Renamed Java")?;
    assert_eq!(
        list(&saves)?
            .iter()
            .find(|w| w.path == direct)
            .unwrap()
            .name,
        "Renamed Java"
    );
    delete(&saves, world)?;
    level
        .compound_mut("Data")
        .unwrap()
        .set("version", Tag::Int(19133));
    std::fs::write(source.join("level.dat"), nbt::write_gzip(&level)?)?;
    assert!(import_world(&saves, &source).is_err());
    assert_eq!(list(&saves)?.len(), 2);
    assert!(import_world(&source.join("nested"), &source).is_err());
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn deletion_is_confined() -> Result<()> {
    let root = std::env::temp_dir().join(format!("oxide-worlds-{}", std::process::id()));
    let world = create(&root, "../World : one", "-173")?;
    assert_eq!(list(&root)?.len(), 1);
    assert_eq!(list(&root)?[0].name, "../World : one");
    let other = root.join("outside");
    std::fs::create_dir_all(&other)?;
    let forged = World {
        path: root.clone(),
        name: "bad".into(),
        seed: String::new(),
    };
    assert!(delete(&root, &forged).is_err());
    delete(&root, &world)?;
    assert!(list(&root)?.is_empty());
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn hydra_worlds_load() -> Result<()> {
    let root = std::env::temp_dir().join(format!("oxide-hydra-worlds-{}", std::process::id()));
    let folder = root.join("Old");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(
        folder.join("hydra-world.json"),
        r#"{"name":"Old world","seed":"7"}"#,
    )?;
    let worlds = list(&root)?;
    assert_eq!((worlds.len(), worlds[0].seed.as_str()), (1, "7"));
    rename(&root, &worlds[0], "Renamed")?;
    assert_eq!(list(&root)?[0].name, "Renamed");
    assert!(!folder.join("oxide-world.json").exists());
    std::fs::write(folder.join(".hydra-importing"), [])?;
    assert!(list(&root)?.is_empty());
    std::fs::remove_dir_all(root)?;
    Ok(())
}
#[test]
fn world_zip_export_and_import_roundtrip() -> Result<()> {
    use std::io::Write as _;
    let root = std::env::temp_dir().join(format!("oxide-zip-test-{}", std::process::id()));
    let saves = root.join("saves");
    let world = create(&saves, "Exported World", "42")?;
    let level = world.path.join("world");
    crate::world_save::create(&level, "Exported World", 42)?;
    std::fs::create_dir_all(level.join("DIM-1/region"))?;
    std::fs::write(level.join("DIM-1/region/r.0.0.mcr"), b"region-bytes")?;
    let zip = root.join("export.zip");
    export_world_zip(&saves, &world, &zip)?;
    {
        let mut archive = zip::ZipArchive::new(std::fs::File::open(&zip)?)?;
        assert!(archive.by_name("oxide-world.json").is_ok());
        assert!(archive.by_name("world/level.dat").is_ok());
        assert!(archive.by_name("world/DIM-1/region/r.0.0.mcr").is_ok());
    }
    let target = root.join("restored");
    let imported = import_world_zip(&target, &zip)?;
    assert_eq!(imported.name, "Exported World");
    assert_eq!(imported.seed, "42");
    assert!(level_dir(&imported).join("level.dat").is_file());
    assert!(level_dir(&imported).join("DIM-1/region/r.0.0.mcr").is_file());
    assert_eq!(list(&target)?.len(), 1);
    // An R11-layout world folder (hydra-world.json + world/level.dat) zipped
    // inside a top-level folder imports too.
    let folder = root.join("legacy").join("OldR11");
    crate::world_save::create(&folder.join("world"), "R11 World", 7)?;
    std::fs::write(
        folder.join("hydra-world.json"),
        r#"{"name":"R11 World","seed":"7"}"#,
    )?;
    let legacy_zip = root.join("legacy.zip");
    {
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&legacy_zip)?);
        let options = zip::write::SimpleFileOptions::default();
        for (name, path) in [
            ("OldR11/hydra-world.json", folder.join("hydra-world.json")),
            ("OldR11/world/level.dat", folder.join("world/level.dat")),
        ] {
            writer.start_file(name, options)?;
            writer.write_all(&std::fs::read(path)?)?;
        }
        writer.finish()?;
    }
    let imported_r11 = import_world_zip(&target, &legacy_zip)?;
    assert_eq!(imported_r11.name, "R11 World");
    assert_eq!(imported_r11.seed, "7");
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn world_zip_rejects_unsafe_paths() -> Result<()> {
    use std::io::Write as _;
    let root = std::env::temp_dir().join(format!("oxide-zip-bad-{}", std::process::id()));
    std::fs::create_dir_all(&root)?;
    let zip = root.join("bad.zip");
    {
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&zip)?);
        writer.start_file("../escape.txt", zip::write::SimpleFileOptions::default())?;
        writer.write_all(b"nope")?;
        writer.finish()?;
    }
    let saves = root.join("saves");
    assert!(import_world_zip(&saves, &zip).is_err());
    assert!(!root.join("escape.txt").exists());
    std::fs::remove_dir_all(root)?;
    Ok(())
}

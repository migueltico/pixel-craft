use crate::project::*;
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{Cursor, Read, Write},
    path::Path,
    sync::Arc,
};

pub fn read_limited(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 26 * 1024 * 1024;
    let mut data = vec![];
    File::open(path)
        .map_err(|e| e.to_string())?
        .take(LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > LIMIT {
        return Err("El archivo supera el límite de lectura de 26 MiB.".into());
    }
    Ok(data)
}
pub fn write_json(path: &Path, data: &impl Serialize) -> Result<()> {
    let parent = path.parent().ok_or("Elige una carpeta válida.")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    serde_json::to_writer(tmp.as_file_mut(), data).map_err(|e| e.to_string())?;
    tmp.flush()
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}
pub fn open_project(path: &Path) -> Result<Project> {
    let p: Project = serde_json::from_slice(&read_limited(path)?)
        .map_err(|e| format!("No se pudo leer el proyecto. {e}"))?;
    p.validate()?;
    Ok(p)
}
pub fn import_png(path: &Path) -> Result<Character> {
    let bytes = read_limited(path)?;
    let (w, h) = image::ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::Png)
        .into_dimensions()
        .map_err(|e| format!("No se pudo leer el PNG. {e}"))?;
    dimensions(w, h)?;
    let label = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Sprite");
    let label: String = label.chars().filter(|c| !c.is_control()).take(56).collect();
    let mut c = Character::new(
        if label.trim().is_empty() {
            "Sprite"
        } else {
            &label
        },
        w,
        h,
    )?;
    let bitmap = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    c.base.cels[0] = Cel(Arc::new(bitmap.into_rgba8().into_raw()));
    Ok(c)
}

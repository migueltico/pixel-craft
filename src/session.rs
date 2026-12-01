use crate::{
    edit::{self, Edit},
    example,
    project::*,
    storage,
    workspace::Workspace,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions, TryLockError},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
struct Point {
    project: Arc<Project>,
    selection: Selection,
    revision: u64,
}
#[derive(Serialize, Deserialize)]
struct Draft {
    project: Project,
    selection: Selection,
    file: Option<PathBuf>,
    dirty: bool,
}
struct Journal {
    path: PathBuf,
    _lock: File,
}
impl Journal {
    fn claim(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        for i in 1..=256 {
            let lock = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(dir.join(format!("sesion-{i}.lock")))
                .map_err(|e| e.to_string())?;
            match lock.try_lock() {
                Ok(()) => {
                    return Ok(Self {
                        path: dir.join(format!("sesion-{i}.json")),
                        _lock: lock,
                    });
                }
                Err(TryLockError::WouldBlock) => continue,
                Err(TryLockError::Error(e)) => return Err(e.to_string()),
            }
        }
        Err("Hay demasiadas sesiones abiertas.".into())
    }
    fn read(&self) -> Result<Option<Draft>> {
        if !self.path.exists() {
            return Ok(None);
        }
        let mut draft: Draft = serde_json::from_slice(&storage::read_limited(&self.path)?)
            .map_err(|e| e.to_string())?;
        if !draft.dirty
            && let Some(path) = &draft.file
        {
            match storage::open_project(path) {
                Ok(stored) => draft.project = stored,
                Err(_) => {
                    draft.file = None;
                    draft.dirty = true;
                }
            }
        }
        draft.project.validate()?;
        if draft.project.check_selection(draft.selection).is_err() {
            draft.selection = Selection::default();
        }
        Ok(Some(draft))
    }
}
pub struct Session {
    pub workspace: Workspace,
    controls_path: PathBuf,
    current: Point,
    saved: Option<u64>,
    serial: u64,
    pub file: Option<PathBuf>,
    past: VecDeque<Point>,
    future: Vec<Point>,
    journal: Option<Journal>,
    notice: Option<String>,
}
impl Session {
    pub fn start(dir: &Path) -> Self {
        let journal = Journal::claim(dir);
        let mut notice = journal
            .as_ref()
            .err()
            .map(|e| format!("La recuperación local no está disponible. {e}"));
        let journal = journal.ok();
        let mut draft = None;
        if let Some(j) = &journal {
            match j.read() {
                Ok(value) => {
                    draft = value;
                    if draft.as_ref().is_some_and(|d| d.dirty) {
                        notice = Some("Se recuperó tu borrador.".into());
                    }
                }
                Err(e) => {
                    let backup = j.path.with_extension(format!(
                        "{}.bak",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_nanos()
                    ));
                    notice = Some(match fs::copy(&j.path, &backup) {
                        Ok(_) => format!(
                            "No se pudo abrir el borrador. Se conservó en {}. {e}",
                            backup.display()
                        ),
                        Err(_) => {
                            format!("No se pudo abrir el borrador en {}. {e}", j.path.display())
                        }
                    });
                }
            }
        }
        let d = draft.unwrap_or_else(|| Draft {
            project: example::project(),
            selection: example::selection(),
            file: None,
            dirty: false,
        });
        let controls_path = dir.join("atajos.json");
        let mut workspace = Workspace::default();
        if controls_path.exists() {
            match storage::read_limited(&controls_path)
                .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
            {
                Ok(bindings) => workspace.bindings = bindings,
                Err(error) => notice = Some(format!("No se pudieron cargar los atajos. {error}")),
            }
        }
        Self {
            workspace,
            controls_path,
            current: Point {
                project: Arc::new(d.project),
                selection: d.selection,
                revision: 0,
            },
            saved: (!d.dirty).then_some(0),
            serial: 0,
            file: d.file,
            past: VecDeque::new(),
            future: vec![],
            journal,
            notice,
        }
    }
    pub fn project(&self) -> &Project {
        &self.current.project
    }
    pub fn revision(&self) -> u64 {
        self.serial
    }
    pub fn snapshot(&self) -> Arc<Project> {
        Arc::clone(&self.current.project)
    }
    pub fn dirty(&self) -> bool {
        self.saved != Some(self.current.revision)
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }
    pub fn selection(&self) -> Selection {
        self.current.selection
    }
    pub fn select(&mut self, s: Selection) -> Result<()> {
        self.project().check_selection(s)?;
        if self.current.selection.character != s.character
            || self.current.selection.layer != s.layer
        {
            self.workspace.active_bone = None;
            self.workspace.active_joint = None;
        }
        if self.current.selection != s {
            self.workspace.region = None;
            self.workspace.edit_bone = None;
        }
        if self.current.selection.character != s.character || self.current.selection.clip != s.clip
        {
            self.workspace.active_tag = None;
        }
        self.current.selection = s;
        Ok(())
    }
    pub fn set_bindings(&mut self, bindings: crate::controls::Bindings) -> Result<()> {
        if self.workspace.bindings != bindings {
            storage::write_json(&self.controls_path, &bindings)?;
            self.workspace.bindings = bindings;
        }
        Ok(())
    }
    pub fn patch_workspace(&mut self, changes: serde_json::Value) -> Result<()> {
        let c = &self.project().characters[self.selection().character];
        let mut next = self.workspace.clone();
        next.patch(changes.clone(), c.width, c.height)?;
        if let Some(name) = &next.active_tag
            && !self
                .selection()
                .clip
                .is_some_and(|i| c.clips[i].tags.iter().any(|t| &t.name == name))
        {
            return Err("La etiqueta no existe en la animación activa.".into());
        }
        if changes.get("edit_bone").is_some()
            && changes.get("active_bone").is_none()
            && next.tool == crate::workspace::Tool::Bone
        {
            next.active_bone = next.edit_bone.clone();
        }
        if next.active_bone.is_none()
            || next.active_bone != self.workspace.active_bone
                && changes.get("active_joint").is_none()
        {
            next.active_joint = None;
        }
        if let Some(n) = &next.active_bone {
            crate::rig::find(c, self.selection().layer, n)?;
        }
        if let Some(group) = &next.edit_bone {
            let s = self.selection();
            crate::rig::target(c, s, Some(group))?;
        }
        self.set_bindings(next.bindings.clone())?;
        self.workspace = next;
        Ok(())
    }
    pub fn slot(&self) -> Option<u16> {
        self.journal
            .as_ref()?
            .path
            .file_stem()?
            .to_str()?
            .strip_prefix("sesion-")?
            .parse()
            .ok()
    }
    fn checkpoint(&mut self) {
        if let Some(j) = &self.journal {
            let draft = Draft {
                project: self.project().clone(),
                selection: self.current.selection,
                file: self.file.clone(),
                dirty: self.saved != Some(self.current.revision),
            };
            if let Err(e) = storage::write_json(&j.path, &draft) {
                self.notice = Some(format!(
                    "La copia de recuperación falló. Guarda tu proyecto. {e}"
                ));
            }
        }
    }
    pub fn replace(
        &mut self,
        project: Project,
        selection: Selection,
        file: Option<PathBuf>,
        dirty: bool,
    ) -> Result<()> {
        project.validate()?;
        project.check_selection(selection)?;
        self.serial += 1;
        self.current = Point {
            project: Arc::new(project),
            selection,
            revision: self.serial,
        };
        self.saved = (!dirty).then_some(self.serial);
        self.file = file;
        self.workspace.active_tag = None;
        self.workspace.region = None;
        self.workspace.edit_bone = None;
        self.workspace.active_bone = None;
        self.workspace.active_joint = None;
        self.workspace.rig_mode = crate::workspace::RigMode::Edit;
        self.workspace.pattern = Default::default();
        self.workspace.pan = [0., 0.];
        self.past.clear();
        self.future.clear();
        self.workspace.playing = false;
        self.checkpoint();
        Ok(())
    }
    fn commit(&mut self, project: Project, before: Selection, after: Selection) -> Result<()> {
        project.validate()?;
        project.check_selection(after)?;
        if before.character != after.character
            || before.clip != after.clip
            || self.workspace.active_tag.as_ref().is_some_and(|name| {
                !after.clip.is_some_and(|i| {
                    project.characters[after.character].clips[i]
                        .tags
                        .iter()
                        .any(|t| &t.name == name)
                })
            })
        {
            self.workspace.active_tag = None;
        }
        if before.character != after.character
            || before.layer != after.layer
            || self.workspace.active_bone.as_ref().is_some_and(|n| {
                crate::rig::find(&project.characters[after.character], after.layer, n).is_err()
            })
        {
            self.workspace.active_bone = None;
            self.workspace.active_joint = None;
        }
        if self.current.selection != after || before != after {
            self.workspace.region = None;
            self.workspace.edit_bone = None;
        }
        if self.workspace.edit_bone.as_ref().is_some_and(|n| {
            crate::rig::key(
                project.characters[after.character].frame(after).unwrap(),
                after.layer,
                n,
            )
            .is_none()
        }) {
            self.workspace.edit_bone = None;
        }
        if project == *self.current.project {
            self.current.selection = after;
            return Ok(());
        }
        self.current.selection = before;
        self.serial += 1;
        let old = std::mem::replace(
            &mut self.current,
            Point {
                project: Arc::new(project),
                selection: after,
                revision: self.serial,
            },
        );
        if self.past.len() == 48 {
            self.past.pop_front();
        }
        self.past.push_back(old);
        self.future.clear();
        self.checkpoint();
        Ok(())
    }
    pub fn edit(&mut self, before: Selection, op: Edit) -> Result<()> {
        let mut p = self.project().clone();
        let target = (before == self.selection())
            .then_some(self.workspace.edit_bone.as_deref())
            .flatten();
        let active = (before == self.selection())
            .then_some(self.workspace.region.as_ref())
            .flatten();
        let after = edit::apply_target(&mut p, before, op.with_selection(active), target)?;
        self.commit(p, before, after)
    }
    pub fn import(&mut self, before: Selection, mut c: Character) -> Result<()> {
        self.current.project.check_selection(before)?;
        let mut p = self.project().clone();
        let original = c.name.clone();
        for n in 2..=65 {
            if !p
                .characters
                .iter()
                .any(|other| other.name.to_lowercase() == c.name.to_lowercase())
            {
                break;
            }
            c.name = format!("{original} {n}");
        }
        let after = edit::insert_character(&mut p, c)?;
        self.commit(p, before, after)
    }
    pub fn travel(&mut self, redo: bool) -> Result<()> {
        if redo {
            let p = self.future.pop().ok_or("No hay cambios para rehacer.")?;
            self.past.push_back(std::mem::replace(&mut self.current, p));
        } else {
            let p = self
                .past
                .pop_back()
                .ok_or("No hay cambios para deshacer.")?;
            self.future.push(std::mem::replace(&mut self.current, p));
        }
        self.serial += 1;
        self.workspace.playing = false;
        self.workspace.active_tag = None;
        self.workspace.region = None;
        self.workspace.edit_bone = None;
        self.workspace.active_bone = None;
        self.workspace.active_joint = None;
        self.checkpoint();
        Ok(())
    }
    pub fn save(&mut self, path: &Path) -> Result<()> {
        storage::write_json(path, self.project())?;
        self.file = Some(path.to_owned());
        self.saved = Some(self.current.revision);
        self.checkpoint();
        Ok(())
    }
    pub fn batch(&mut self, steps: Vec<crate::edit::Step>) -> Result<()> {
        if steps.is_empty() || steps.len() > 256 {
            return Err("Un lote admite de 1 a 256 operaciones.".into());
        }
        let before = self.selection();
        let mut next = before;
        let mut p = self.project().clone();
        for (i, step) in steps.into_iter().enumerate() {
            let target = step.selection.unwrap_or(next);
            let group = step.bone.as_deref().or_else(|| {
                (target == before)
                    .then_some(self.workspace.edit_bone.as_deref())
                    .flatten()
            });
            let active = (target == before)
                .then_some(self.workspace.region.as_ref())
                .flatten();
            next = edit::apply_target(&mut p, target, step.operation.with_selection(active), group)
                .and_then(|s| {
                    p.validate()?;
                    Ok(s)
                })
                .map_err(|e| format!("Operación {}: {e}", i + 1))?;
        }
        self.commit(p, before, next)
    }
    pub fn load_ik_example(&mut self) -> Result<()> {
        let (p, s) = example::articulated()?;
        self.replace(p, s, None, false)?;
        self.workspace.tool = crate::workspace::Tool::Bone;
        self.workspace.tab = crate::workspace::Tab::Rig;
        self.workspace.active_bone = Some("Pie".into());
        self.workspace.rig_mode = crate::workspace::RigMode::Pose;
        self.workspace.ik_mode = true;
        self.workspace.ik_links = 3;
        self.workspace.onion = false;
        self.workspace.preview_running = false;
        Ok(())
    }
    pub fn open(&mut self, path: &Path) -> Result<()> {
        let p = storage::open_project(path)?;
        let s = Selection {
            clip: (!p.characters[0].clips.is_empty()).then_some(0),
            ..Selection::default()
        };
        self.replace(p, s, Some(path.to_owned()), false)
    }
}

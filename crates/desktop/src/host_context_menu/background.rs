//! Directory-list background uses the folder menu, with the view root as target.
use super::*;

pub(super) struct DirectoryMenu {
    pub root: LocatedFile,
    pub items: Vec<Item>,
    pub icons: BTreeMap<u64, chrome_ui::Icon>,
    pub actions: BTreeMap<u64, semantic::Command>,
}

impl DirectoryMenu {
    pub fn matches(&self, host: &Browser) -> bool {
        let tab = &host.tabs[host.active];
        tab.kind == TabKind::Directory
            && !tab.unavailable
            && !tab.relocating
            && tab.directory_projection_current()
            && tab.view.as_ref().and_then(|v| v.root_file.as_ref()) == Some(&self.root)
    }
}

pub(super) fn applicable(command: MenuCommand) -> bool {
    matches!(
        command,
        MenuCommand::CopyPath
            | MenuCommand::Terminal
            | MenuCommand::Properties
            | MenuCommand::LockOwners
            | MenuCommand::Bookmark
            | MenuCommand::Paste
            | MenuCommand::MoreOptions
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use fm_settings::context_menu::{ContextMenuPreferences, MenuLevel, Placement};

    fn row(key: &str) -> Item {
        let idx = MENU_COMMANDS
            .iter()
            .position(|spec| spec.key == key)
            .unwrap();
        Item::command(ID_BASE + idx as u64, key)
    }

    #[test]
    fn background_uses_folder_preferences_and_keeps_its_target_safe() {
        let mut model = Model::plain(vec![
            row("system-copy-path"),
            row("system-terminal"),
            Item::command(7_970_000, "Demo"),
            row("system-properties"),
        ]);
        model.quick = Some(vec![row("clipboard-paste"), row("recycle"), row("rename")]);
        restrict(&mut model);
        assert_eq!(model.quick.as_ref().unwrap(), &[row("clipboard-paste")]);
        let mut prefs = ContextMenuPreferences::default();
        // The host remembers verified Shell captions before the editor can place them.
        prefs.remember(vec!["Demo".into()]);
        let mut cache = customization::LayoutCache::default();
        let render = |cache: &mut customization::LayoutCache, prefs: &ContextMenuPreferences| {
            customization::apply_layout(
                model.clone(),
                cache.get(prefs),
                false,
                &BTreeMap::new(),
                None,
                None,
            )
        };
        assert!(
            render(&mut cache, &prefs)
                .items
                .iter()
                .any(|i| i.id == row("system-copy-path").id)
        );
        prefs.layout = vec![
            Placement {
                key: "system-copy-path".into(),
                level: MenuLevel::Hidden,
            },
            Placement {
                key: "shell:Demo".into(),
                level: MenuLevel::Root,
            },
            Placement {
                key: "system-terminal".into(),
                level: MenuLevel::Root,
            },
        ];
        let items = render(&mut cache, &prefs).items;
        assert!(!items.iter().any(|i| i.id == row("system-copy-path").id));
        let at = |id| items.iter().position(|i| i.id == id)
            .unwrap_or_else(|| panic!("missing command {id}: {items:?}"));
        assert!(at(7_970_000) < at(row("system-terminal").id));
    }
}

pub(super) fn restrict(model: &mut Model) {
    fn filter(items: &mut Vec<Item>) {
        items.retain_mut(|item| {
            if let Some(spec) = item
                .id
                .checked_sub(ID_BASE)
                .and_then(|idx| MENU_COMMANDS.get(idx as usize))
            {
                return applicable(spec.command);
            }
            if item.id == 73201
                && let chrome_ui::model::Kind::Submenu(children) = &mut item.kind
            {
                filter(children);
                return !children.is_empty();
            }
            matches!(item.id, WINDOWS_EXTENSIONS_ID | SEARCH_MENU_ID)
                || pinned::is_pin(item.id)
                || extension_policy::native_node(item.id).is_some()
                || extension_policy::is_native_menu_fallback(item.id)
        });
    }
    if let Some(quick) = &mut model.quick {
        filter(quick);
    }
    filter(&mut model.items);
}

impl Browser {
    pub(super) fn open_compact_background(
        &mut self,
        root: LocatedFile,
        anchor: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.close_file_context(cx);
        self.close_chrome_menu();
        self.close_view_menu(cx);
        self.menu = false;
        self.directory_marquee_cancel(cx);
        self.file_context_warm.clear();
        self.file_context.generation = next();
        let Some(binding) = self.file_context_binding(cx) else {
            return false;
        };
        let (items, icons, actions) = self.background_controls(cx);
        self.file_context.background = Some(DirectoryMenu {
            root: root.clone(),
            items,
            icons,
            actions,
        });
        self.file_context.binding = Some(binding);
        self.file_context.anchor = anchor;
        self.file_context.screen =
            physical_point(self.native_handle, anchor, window.scale_factor());
        self.file_context.opened_at = Some(Instant::now());
        self.file_context.focus_pending = true;
        self.file_context.pinned = self
            .file_context_layout
            .get(&self.preferences.read(cx).prefs.context_menu)
            .pinned();
        self.finish_compact_file_context(binding, vec![root], cx);
        true
    }

    pub(super) fn run_background_command(
        &mut self,
        root: LocatedFile,
        command: MenuCommand,
        cx: &mut Context<Self>,
    ) {
        let command = match command {
            MenuCommand::CopyPath => SystemCommand::CopyPath,
            MenuCommand::Properties => SystemCommand::Properties,
            MenuCommand::Terminal => SystemCommand::Terminal,
            MenuCommand::Paste => return self.paste_files(cx),
            MenuCommand::Bookmark => return self.bookmark_current(cx),
            MenuCommand::LockOwners => return self.open_lock_owners(vec![root], cx),
            _ => return,
        };
        self.submit_captured_system(
            SystemRequest {
                schema: SYSTEM_COMMAND_SCHEMA,
                id: next(),
                origin: CommandOrigin::Menu,
                session: self.tabs[self.active].session.id,
                command,
                files: vec![root],
            },
            cx,
        );
    }
}

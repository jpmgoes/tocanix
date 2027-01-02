use super::*;
use uuid::Uuid;

pub(super) struct Panel {
    pub name: String,
    pub popup: bool,
    pub armed: bool,
    pub items: Vec<(String, String)>,
    pub selected: String,
    pub image: Option<Texture>,
    pub error: Option<String>,
    pub focus: FocusHandle,
    pub bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    generation: Uuid,
    tx: Sender<(Uuid, Value)>,
}
pub(super) enum Update {
    Items(Vec<(String, String)>),
    Frame(Texture),
    Failure(String),
    Finished,
}
impl Panel {
    pub fn send(&self, action: Value) {
        let _ = self.tx.send((self.generation, action));
    }
    pub fn select(&mut self, id: String, w: &mut Window) {
        self.generation = Uuid::new_v4();
        self.focus.focus(w);
        self.error = None;
        if let Some(old) = self.image.take() {
            let _ = w.drop_image(old);
        }
        self.selected = id;
        self.send(json!({"op":"open","id":self.selected}));
    }
    pub fn click(&mut self, pos: Point<Pixels>) {
        let Some(im) = self.image.as_ref() else {
            return;
        };
        let size = im.size(0);
        let b = ObjectFit::Contain.get_bounds(self.bounds.get(), size);
        if b.contains(&pos) {
            self.armed = true;
            let x = ((pos.x - b.origin.x) / b.size.width * u32::from(size.width) as f32) as u32;
            let y = ((pos.y - b.origin.y) / b.size.height * u32::from(size.height) as f32) as u32;
            self.send(json!({"op":"click","x":x,"y":y}));
        }
    }
    pub fn key(&self, k: &Keystroke, cx: &mut Cx) {
        if !self.armed || self.image.is_none() {
            return;
        }
        if k.modifiers.platform || k.modifiers.control {
            if k.key == "v"
                && let Some(text) = cx.read_from_clipboard().and_then(|c| c.text())
            {
                self.send(json!({"op":"paste","text":text}));
            } else if k.key == "a" {
                self.send(json!({"op":"select"}));
            }
            return;
        }
        let key = match k.key.as_str() {
            "enter" => "Enter",
            "backspace" => "Backspace",
            "tab" => "Tab",
            "space" => "Space",
            "up" => "ArrowUp",
            "down" => "ArrowDown",
            "left" => "ArrowLeft",
            "right" => "ArrowRight",
            "delete" => "Delete",
            "home" => "Home",
            "end" => "End",
            _ => k.key_char.as_deref().unwrap_or(&k.key),
        };
        self.send(json!({"op":"key","key":key}));
    }
}
impl Desk {
    pub fn show_panel(&mut self, p: Profile, w: &mut Window, cx: &mut Cx) {
        self.open_panel(p, None, w, cx);
    }
    pub fn open_panel(&mut self, p: Profile, ticket: Option<Uuid>, w: &mut Window, cx: &mut Cx) {
        if !p.embedded_extensions() || self.servers.current.remote {
            return;
        }
        let (tx, rx) = mpsc::channel::<(Uuid, Value)>();
        let updates = self.tx.clone();
        let mut panel = Panel {
            name: p.name.clone(),
            popup: ticket.is_some(),
            armed: ticket.is_none(),
            items: vec![],
            selected: String::new(),
            image: None,
            error: None,
            focus: cx.focus_handle(),
            bounds: Default::default(),
            generation: Uuid::nil(),
            tx,
        };
        if let Some(ticket) = ticket {
            panel.generation = Uuid::new_v4();
            panel.focus.focus(w);
            panel.send(json!({"op":"attach","ticket":ticket}));
        } else {
            panel.select(String::new(), w);
        }
        self.panel = Some(panel);
        ipc::worker(move || {
            let token = Uuid::new_v4().to_string();
            let mut generation = Uuid::nil();
            let mut live = false;
            let mut due = Instant::now();
            loop {
                let wait = if live {
                    due.saturating_duration_since(Instant::now())
                } else {
                    Duration::from_secs(30)
                };
                match rx.recv_timeout(wait) {
                    Ok((g, mut action)) => {
                        let open = action["op"] == "open" || action["op"] == "attach";
                        if open {
                            generation = g;
                        } else if g != generation || !live {
                            continue;
                        }
                        action["token"] = json!(token);
                        match ipc::call::<Value>(Request::Addon(p.clone(), action)) {
                            Ok(data) if data["finished"] == true => {
                                let _ = updates.send(Event::Addon(g, Update::Finished));
                                break;
                            }
                            Ok(data) if open => {
                                let items = data["items"]
                                    .as_array()
                                    .into_iter()
                                    .flatten()
                                    .filter_map(|entry| {
                                        Some((
                                            entry["id"].as_str()?.to_owned(),
                                            entry["name"].as_str()?.to_owned(),
                                        ))
                                    })
                                    .collect();
                                let _ = updates.send(Event::Addon(g, Update::Items(items)));
                                live = true;
                            }
                            Err(e) => {
                                let _ =
                                    updates.send(Event::Addon(g, Update::Failure(e.to_string())));
                                live = false;
                            }
                            _ => {}
                        }
                        due = Instant::now() + Duration::from_millis(35);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(_) if !live => continue,
                    Err(_) => {
                        let update = match ipc::addon_frame(&p, &token) {
                            Ok(Some(im)) => Update::Frame(texture(im)),
                            Ok(None) => {
                                let _ = updates.send(Event::Addon(generation, Update::Finished));
                                break;
                            }
                            Err(e) => {
                                live = false;
                                Update::Failure(e.to_string())
                            }
                        };
                        if updates.send(Event::Addon(generation, update)).is_err() {
                            break;
                        }
                        due = Instant::now() + Duration::from_millis(190);
                    }
                }
            }
            let _ = ipc::apply(Request::Addon(p, json!({"op":"close","token":token})));
        });
    }
    pub fn panel_update(&mut self, g: Uuid, ev: Update, w: &mut Window) {
        let Some(panel) = self.panel.as_mut().filter(|a| a.generation == g) else {
            return;
        };
        let old = match ev {
            Update::Finished => return self.close_panel(w),
            Update::Frame(im) => panel.image.replace(im),
            Update::Items(items) => {
                panel.items = items;
                None
            }
            Update::Failure(msg) => {
                panel.error = Some(msg);
                panel.image.take()
            }
        };
        if let Some(old) = old {
            let _ = w.drop_image(old);
        }
    }
    pub fn close_panel(&mut self, w: &mut Window) {
        if let Some(panel) = self.panel.take() {
            if let Some(im) = panel.image {
                let _ = w.drop_image(im);
            }
            if let Some(v) = &self.viewer {
                v.focus.focus(w)
            } else {
                self.base_focus.focus(w)
            }
        }
    }
}

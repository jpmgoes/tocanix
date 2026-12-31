use super::*;

fn paragraph(s: impl Into<SharedString>, c: Palette) -> Div {
    div()
        .text_color(c.muted)
        .text_size(px(13.))
        .line_height(px(19.))
        .child(s.into())
}
fn tile(e: Engine, c: Palette) -> Div {
    let glyph = [
        I::Globe,
        I::LayoutDashboard,
        I::Bot,
        I::Map,
        I::Moon,
        I::Frame,
        I::GalleryVerticalEnd,
    ][e.index()]
    .clone();
    let color = rgb([
        0xf18346, 0x37a67a, 0x5685ef, 0xa174ea, 0x8a90bd, 0x29abb5, 0xe06d93,
    ][e.index()]);
    row()
        .size(px(33.))
        .flex_shrink_0()
        .rounded(px(10.))
        .justify_center()
        .bg(shade(color, 0.16))
        .border_1()
        .border_color(shade(color, 0.22))
        .child(icon(glyph, c.fg))
}
fn cap(name: &'static str, yes: bool, c: Palette) -> Div {
    row()
        .gap_1()
        .child(icon(
            if yes { I::CircleCheck } else { I::CircleX },
            if yes { c.green } else { c.muted },
        ))
        .child(label(name, 12., if yes { c.fg } else { c.muted }))
}
impl Desk {
    pub(super) fn marketplace(&self, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let cat = &self.catalog;
        let e = cat.chosen;
        let item = cat.item(e);
        let local = &item.local;
        let active = self
            .active
            .iter()
            .filter(|p| !p.external && p.engine.group() == e)
            .count();
        let count = self
            .lib
            .profiles
            .iter()
            .filter(|p| p.engine.group() == e)
            .count();
        let checking = cat.items.iter().any(|i| i.checking);
        let mut list = col()
            .id("catalog-list")
            .min_h_0()
            .h_full()
            .w(px(212.))
            .flex_shrink_0()
            .overflow_y_scroll()
            .gap(px(6.))
            .py_1();
        for engine in provider::ALL {
            let info = cat.item(engine);
            let current = e == engine;
            let activation =
                engine == Engine::CloakBrowser && info.local.ready() && !provider::licensed();
            let upgrade = info.local.ready()
                && info
                    .latest
                    .as_ref()
                    .is_some_and(|v| v != &info.local.version);
            let sub = if activation {
                format!("v{}  ·  Ativar", info.local.version)
            } else if upgrade {
                format!("v{}  ·  Atualizar", info.local.version)
            } else if info.local.ready() {
                format!("v{}  ·  {}", info.local.version, info.local.origin)
            } else if let Some(v) = &info.latest {
                format!("v{v} disponível")
            } else {
                "Não instalado".into()
            };
            list = list.child(
                button(
                    format!("pkg-{}", engine.package()),
                    c,
                    cx,
                    move |s, w, _| {
                        s.base_focus.focus(w);
                        s.catalog.chosen = engine;
                        s.catalog.confirm = false;
                        s.catalog.changed = Instant::now();
                    },
                )
                .h(px(65.))
                .gap(px(10.))
                .px(px(10.))
                .rounded(px(13.))
                .border_1()
                .border_color(if current { c.accent } else { c.line })
                .bg(if current { c.tint } else { c.card })
                .child(tile(engine, c))
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(3.))
                        .child(title(
                            engine.provider(),
                            14.,
                            if current { c.accent } else { c.fg },
                        ))
                        .child(label(sub, 11.5, c.muted).truncate()),
                )
                .when(info.job.is_some(), |b| {
                    b.child(busy(format!("pkg-spin{}", engine.index()), c))
                })
                .when(info.job.is_none() && info.local.ready(), |b| {
                    b.child(dot(if activation {
                        c.red
                    } else if upgrade {
                        c.accent
                    } else {
                        c.green
                    }))
                }),
            );
        }
        let mut actions = row().gap_2().h(px(42.)).flex_shrink_0();
        if let Some(step) = &item.job {
            actions = actions
                .child(busy("installing", c))
                .child(title(step.clone(), 13., c.accent).truncate());
        } else if cat.confirm {
            actions = actions
                .child(title("Remover do app?", 13., c.fg))
                .child(spacer())
                .child(
                    button("keep", c, cx, |s, _, _| s.catalog.confirm = false)
                        .child(label("Voltar", 13., c.muted)),
                )
                .child(
                    button("remove-yes", c, cx, move |s, _, _| s.manage(e, Job::Remove))
                        .bg(shade(c.red, 0.12))
                        .child(title("Confirmar", 13., c.red)),
                );
        } else if active > 0 {
            actions = actions.child(dot(c.green)).child(label(
                "Encerre as sessões para alterar o pacote.",
                13.,
                c.fg,
            ));
        } else {
            let action = if local.ready() { "Atualizar" } else { "Baixar" };
            actions = actions.child(
                button("pkg-get", c, cx, move |s, _, _| s.manage(e, Job::Get))
                    .bg(c.accent)
                    .child(icon(I::ArrowDown, c.ink))
                    .child(title(action, 14., c.ink)),
            );
            if local.ready() {
                actions = actions.child(
                    button("pkg-remove", c, cx, |s, _, _| s.catalog.confirm = true)
                        .child(title("Remover", 13., c.red)),
                );
            } else if provider::can_restore(e) {
                actions = actions.child(
                    button("pkg-use", c, cx, move |s, _, _| s.manage(e, Job::Restore))
                        .child(title("Usar original", 13., c.accent)),
                );
            }
        }
        let requirements = match e {
            Engine::BrowserUse | Engine::Skyvern => "uv  ·  Python 3.12  ·  Chrome",
            Engine::Crawl4AI => "uv  ·  Python 3.12  ·  Chromium",
            Engine::Obscura => "GitHub Releases  ·  macOS  ·  SHA-256",
            Engine::CloakBrowser => "npm  ·  Node.js 22.12+  ·  Licença",
            _ => "npm  ·  Node.js  ·  Firefox",
        };
        let f = ease(cat.changed);
        let version = if local.ready() {
            format!("v{}", local.version)
        } else {
            "Ausente".into()
        };
        let latest = item
            .latest
            .as_ref()
            .map(|v| format!("v{v}"))
            .unwrap_or_else(|| {
                if item.checking {
                    "Buscando…".into()
                } else {
                    "Indisponível".into()
                }
            });
        let mut card=col().gap(px(13.)).px(px(20.)).py(px(17.)).bg(c.card).rounded(px(16.)).border_1().border_color(c.line).flex_shrink_0()
            .child(row().gap_2().child(title(e.provider(),21.,c.fg)).child(spacer()).child(badge(if e==Engine::Chrome{"Chrome + Firefox"}else{e.browser()},c)))
            .child(paragraph(e.about(),c))
            .child(row().gap_3().child(cap("Janela",e.window(),c)).child(cap("Embutido",true,c)).child(cap("Headless",true,c)).child(cap("Proxy",e.proxy(),c)))
            .child(div().bg(c.line).h(px(1.)))
            .child(row().gap_4()
                .child(col().flex_1().gap_1().child(label("No app",12.,c.muted)).child(title(version,14.,c.fg)))
                .child(col().flex_1().gap_1().child(label("Disponível",12.,c.muted)).child(title(latest,14.,c.fg)))
                .child(col().flex_1().gap_1().child(label("Perfis",12.,c.muted)).child(title(count.to_string(),14.,c.fg))))
            .child(actions)
            .child(paragraph(if cat.confirm{
                if local.dir.is_some(){"Só a instalação do app será excluída. Seus perfis e opções serão mantidos."}
                else{"Apenas desativa o pacote original no app. Seus perfis e a instalação original serão mantidos."}
            }else{requirements},c));
        if let Some(msg) = &item.error {
            card = card.child(paragraph(msg.clone(), c).text_color(c.red));
        }
        if e == Engine::CloakBrowser && local.ready() {
            if provider::licensed() {
                card = card.child(label("Licença detectada", 13., c.green));
            } else if let Some(dir) = &local.dir {
                let login = format!(
                    "node '{}' login",
                    dir.join("node_modules/cloakbrowser/dist/cli.js")
                        .to_string_lossy()
                        .replace('\'', "'\\''")
                );
                card = card.child(
                    row()
                        .gap_2()
                        .child(icon(I::TriangleAlert, c.red))
                        .child(title("Ativação pendente", 13., c.red))
                        .child(spacer())
                        .child(
                            button("license", c, cx, move |s, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(login.clone()));
                                s.notify_with(
                                    Cue::Confirm,
                                    "Execute o comando copiado no Terminal para ativar.",
                                );
                            })
                            .bg(c.tint)
                            .child(label(
                                "Copiar login",
                                13.,
                                c.accent,
                            )),
                        ),
                );
            }
        }
        let field = item.options.clone();
        let opts=col().gap(px(11.)).px(px(20.)).py(px(17.)).rounded(px(16.)).border_1().border_color(c.line).bg(c.card).flex_shrink_0()
            .child(row().child(title("Padrões de inicialização",16.,c.fg)).child(spacer()).child(icon(I::SquareTerminal,c.muted)))
            .child(paragraph(e.reference(),c))
            .child(row().child(entry(&item.options,c,w,cx)))
            .child(row().gap_1()
                .child(button("sample",c,cx,move|_,w,cx|field.update(cx,|i,cx|i.set_value(e.example(),w,cx))).child(title("Exemplo",13.,c.accent)))
                .child(button("clear-opts",c,cx,move |s,w,cx|s.catalog.item(e).options.update(cx,|i,cx|i.set_value("",w,cx))).child(label("Limpar",13.,c.muted)))
                .child(spacer())
                .child(button("pkg-save",c,cx,move|s,_,cx|{
                    let val=text(&s.catalog.item(e).options,cx);
                    match e.save_defaults(&val) { Ok(())=>s.notify_with(Cue::Confirm,"Padrões salvos para as próximas sessões."),Err(err)=>s.warn(err.to_string()) }
                }).child(title("Salvar",13.,c.fg))))
            .child(paragraph("Opções do perfil prevalecem sobre os padrões. Use apenas as flags indicadas acima.",c));
        let right = col()
            .id(("provider-info", e.index()))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .overflow_y_scroll()
            .gap_3()
            .relative()
            .top(px((1. - f) * 8.))
            .opacity(0.55 + 0.45 * f)
            .py_1()
            .child(card)
            .child(opts);
        col()
            .size_full()
            .gap(px(17.))
            .child(
                row()
                    .gap_2()
                    .child(
                        button("pkg-back", c, cx, |s, w, _| s.hide_catalog(w))
                            .child(icon(I::ArrowLeft, c.muted)),
                    )
                    .child(title("Provedores", 26., c.fg).font(font_for(self.lib.theme == 2)))
                    .child(badge(&format!("{} de 7", cat.ready()), c))
                    .child(spacer())
                    .child(
                        button("pkg-refresh", c, cx, |s, _, _| s.catalog.check(&s.tx))
                            .bg(c.card)
                            .border_1()
                            .border_color(c.line)
                            .when(checking, |b| b.child(busy("checking", c)))
                            .when(!checking, |b| b.child(icon(I::Redo, c.muted)))
                            .child(title("Verificar versões", 13., c.fg)),
                    ),
            )
            .child(
                row()
                    .items_start()
                    .gap(px(18.))
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(right),
            )
    }
}

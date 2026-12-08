use std::{path::PathBuf, sync::mpsc, thread};

use anyhow::{anyhow, Result};
use eframe::egui::{self, Color32, RichText};

pub fn run() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 420.0])
            .with_min_inner_size([490.0, 370.0])
            .with_app_id("facilyt-rust"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Facilyt Rust",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Light);
            Ok(Box::<Builder>::default())
        }),
    )
    .map_err(|error| anyhow!("Abrindo o Facilyt Rust: {error}"))
}

#[derive(Default)]
struct Builder {
    manifest: String,
    payload: String,
    output: String,
    task: Option<mpsc::Receiver<Result<PathBuf>>>,
    result: Option<Result<PathBuf>>,
}

impl Builder {
    fn submit(&mut self, ctx: egui::Context) {
        let manifest = PathBuf::from(&self.manifest);
        let payload = PathBuf::from(&self.payload);
        let output = PathBuf::from(&self.output);
        let (tx, rx) = mpsc::channel();
        self.result = None;
        self.task = Some(rx);
        thread::spawn(move || {
            let result = crate::package::pack_new(&manifest, &payload, &output).map(|()| output);
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for Builder {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        if let Some(task) = &self.task {
            self.result = match task.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(anyhow!("O empacotamento foi interrompido.")))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if self.result.is_some() {
                self.task = None;
            }
        }
        let busy = self.task.is_some();
        if busy && ui.input(|input| input.viewport().close_requested()) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, Color32::from_rgb(246, 245, 251));
        egui::Frame::new()
            .inner_margin(egui::Margin::same(25))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.heading(RichText::new("Criar instalador").size(29.0));
                ui.label("Reúna o manifesto e os arquivos compilados do seu aplicativo.");
                ui.add_space(8.0);
                ui.add_enabled_ui(!busy, |ui| {
                    path_field(ui, "Manifesto JSON", &mut self.manifest, || {
                        rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                    });
                    path_field(
                        ui,
                        "Pasta dos arquivos do aplicativo",
                        &mut self.payload,
                        || rfd::FileDialog::new().pick_folder(),
                    );
                    path_field(ui, "Salvar instalador em", &mut self.output, || {
                        rfd::FileDialog::new()
                            .set_file_name("Instalar-Meu-App.run")
                            .save_file()
                    });
                });
                ui.add_space(8.0);
                let filled = [&self.manifest, &self.payload, &self.output]
                    .iter()
                    .all(|value| !value.trim().is_empty());
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !busy && filled,
                            egui::Button::new(
                                RichText::new("Gerar instalador").color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(100, 79, 204))
                            .min_size(egui::vec2(146.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.submit(ui.ctx().clone());
                    }
                    if busy {
                        ui.spinner();
                        ui.label("Empacotando os arquivos…");
                    }
                });
                if let Some(result) = &self.result {
                    match result {
                        Ok(path) => {
                            ui.label(format!("Instalador salvo em {}", path.display()));
                        }
                        Err(err) => {
                            ui.colored_label(Color32::from_rgb(160, 40, 65), format!("{err:#}"));
                        }
                    }
                }
            });
    }
}

fn path_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    pick: impl FnOnce() -> Option<PathBuf>,
) {
    ui.label(label);
    ui.horizontal(|ui| {
        let width = ui.available_width() - 100.0;
        ui.add_sized([width, 27.0], egui::TextEdit::singleline(value));
        if ui.button("Procurar…").clicked() {
            if let Some(path) = pick() {
                *value = path.to_string_lossy().into_owned();
            }
        }
    });
}

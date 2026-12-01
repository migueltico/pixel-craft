use super::*;
use super::{forms::Kind, panels::icon};
use crate::edit::FrameMode;

pub(super) fn timecode(ms: u32) -> String {
    format!(
        "{:02}:{:02}.{:03}",
        ms / 60_000,
        (ms / 1000) % 60,
        ms % 1000
    )
}
const RULER: f32 = 23.;
const FRAMES: f32 = 48.;
const TRACK: f32 = 22.;

impl Editor {
    pub(super) fn timeline(&mut self, ctx: &Context) {
        let project = self.session.snapshot();
        let s = self.session.selection();
        let c = &project.characters[s.character];
        let clip = s.clip.map(|n| &c.clips[n]);
        let min_height = if clip.is_some() { 205. } else { 92. };
        let max_height = (ctx.screen_rect().height() * 0.55).max(min_height);
        TopBottomPanel::bottom("secuenciador").resizable(true).default_height(216.)
            .height_range(min_height..=max_height).frame(frame(PANEL, 10, 5)).show(ctx, |ui| {
            ui.set_min_width(ui.available_width());
            let width = ui.available_width();
            ui.horizontal(|ui| {
                let (symbol,_)=ui.allocate_exact_size(Vec2::splat(15.),Sense::hover());
                Icon::Clip.paint(ui.painter(),symbol.center(),15.,ACCENT);
                txt(ui, "Línea de tiempo", bold(15.), TEXT);
                if let Some(a) = clip && width > 545. {
                    ui.separator();
                    txt(ui, &format!("{} cuadros", a.frames.len()), body(12.), MUTED);
                    if width > 680. {txt(ui, &format!("·  {:.1} fps",a.average_fps()), mono(11.), MUTED);}
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if clip.is_some() {
                        if icon(ui, Icon::Tuning, "Configurar la duración, los FPS y la cantidad de cuadros", false).clicked(){self.begin(Kind::Rate);}
                        if icon(ui, Icon::Plus, "Duplicar el cuadro activo e insertar la copia a continuación", false).clicked(){self.add_frame(FrameMode::Copy);}
                        if width > 605. {
                            ComboBox::from_id_salt("escala temporal").width(55.).selected_text(format!("{:.0}%",self.timeline_zoom*100.)).show_ui(ui,|ui| {
                                for scale in [0.5,1.,1.5,2.,4.] {ui.selectable_value(&mut self.timeline_zoom,scale,format!("{:.0}%",scale*100.));}
                            }).response.on_hover_text("Escala horizontal de la línea de tiempo.");
                        }
                        ui.separator();
                        ui.add_enabled_ui(clip.is_some_and(|a| a.frames.len()>1), |ui| {
                            if icon(ui,Icon::Next,"Cuadro siguiente (→)",false).clicked() {self.step(1);}
                            if icon(ui, if self.session.workspace.playing {Icon::Pause} else {Icon::Play},
                                "Reproducir o pausar (Espacio)",true).clicked(){self.toggle_play();}
                            if icon(ui,Icon::Previous,"Cuadro anterior (←)",false).clicked(){self.step(-1);}
                        });
                    }
                });
            });
            ui.separator();
            let Some(clip) = clip else {
                ui.vertical_centered(|ui| {
                    ui.add_space(14.);
                    if button(ui,Some(Icon::Plus),"Crear animación","Crear un clip independiente a partir de la pose base.",Tone::Selected).clicked(){self.begin(Kind::Clip);}
                });
                return;
            };
            let label_w = if width > 530. {108.} else {68.};
            let total = clip.total_ms();
            let play_ms = clip.start_ms(s.frame) + (self.elapsed as u32).min(clip.frames[s.frame].duration_ms-1);
            ui.horizontal(|ui| {
                txt(ui, &timecode(play_ms), mono(12.), ACCENT);
                txt(ui, &format!("/  {}",timecode(total)),mono(11.),MUTED);
                ui.separator();
                txt(ui,&format!("Cuadro {} de {}",s.frame+1,clip.frames.len()),body(12.),TEXT);
            });
            let mut tagged=clip.tags.iter().collect::<Vec<_>>();
            tagged.sort_by_key(|tag|(tag.from,tag.to));
            let mut ends: Vec<usize> = vec![];
            let lanes:Vec<_>=tagged.into_iter().map(|tag|{
                let lane=ends.iter().position(|end|*end<tag.from).unwrap_or(ends.len());
                if lane==ends.len(){ends.push(tag.to);}else{ends[lane]=tag.to;}
                (tag,lane)
            }).collect();
            let tag_height=TRACK*ends.len() as f32;
            let track_height = RULER + FRAMES + tag_height + TRACK * c.layers.len() as f32;
            ScrollArea::vertical().id_salt("filas del secuenciador").auto_shrink([false,false]).show(ui,|ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x=3.;
                    let (labels,_) = ui.allocate_exact_size(vec2(label_w,track_height),Sense::hover());
                    let pen = ui.painter_at(labels);
                    let left = labels.left()+4.;
                    pen.text(pos2(left,labels.top()+RULER/2.),Align2::LEFT_CENTER,"TIEMPO",mono(9.),MUTED);
                    pen.text(pos2(left,labels.top()+RULER+FRAMES/2.),Align2::LEFT_CENTER,"Cuadros",bold(12.),TEXT);
                    if tag_height>0. {pen.text(pos2(left,labels.top()+RULER+FRAMES+tag_height/2.),Align2::LEFT_CENTER,"Etiquetas",body(11.),MUTED);}
                    for (row, (layer_id,layer)) in c.layers.iter().enumerate().rev().enumerate() {
                        let rect = Rect::from_min_size(pos2(labels.left(),labels.top()+RULER+FRAMES+tag_height+row as f32*TRACK),vec2(label_w,TRACK-1.));
                        if s.layer == layer_id {pen.rect_filled(rect,2,SELECTED);}
                        let tone = if !layer.visible {MUTED} else if s.layer==layer_id {ACCENT} else {TEXT};
                        let eye=Rect::from_min_max(rect.min,pos2(rect.left()+20.,rect.bottom()));
                        (if layer.visible{Icon::Eye}else{Icon::EyeOff}).paint(&pen,eye.center(),13.,tone);
                        let toggle=ui.interact(eye,ui.id().with(("ojo pista",layer_id)),Sense::click()).on_hover_text(if layer.visible{"Ocultar capa en todos los cuadros"}else{"Mostrar capa en todos los cuadros"});
                        if toggle.clicked(){self.edit(Edit::LayerVisibility{layer:layer_id,visible:!layer.visible});}
                        pen.with_clip_rect(rect.shrink2(vec2(2.,0.))).text(rect.left_center()+vec2(20.,0.),Align2::LEFT_CENTER,&layer.name,body(11.),tone);
                        let response=ui.interact(Rect::from_min_max(pos2(rect.left()+20.,rect.top()),rect.max),ui.id().with(("pista",layer_id)),Sense::click_and_drag()).on_hover_text(format!("Seleccionar la capa {} en el cuadro actual.",layer.name));
                        accessible(&response,&format!("Pista {}",layer.name));self.layer_drag(ui,&response,s,layer_id);
                        if response.clicked(){self.select(Selection{layer:layer_id,..s});}
                    }
                    let available=ui.available_width().max(1.);
                    ScrollArea::horizontal().id_salt(("tiempos",s.character,s.clip)).auto_shrink([false,false]).show(ui,|ui| {
                        let nominal=available.max(clip.frames.len() as f32*74.);
                        let px_ms=(nominal * self.timeline_zoom / total as f32).max(0.0001);
                        let (r,_) = ui.allocate_exact_size(vec2((total as f32*px_ms).max(1.),track_height),Sense::hover());
                        let pen=ui.painter_at(r);
                        let ruler=Rect::from_min_size(r.min,vec2(r.width(),RULER));
                        pen.rect_filled(ruler,0,BG);
                        let tick = [5,10,20,25,50,100,200,250,500,1000,2000,5000,10000,30000,60000,300000]
                            .into_iter().find(|v| *v as f32*px_ms>=51.).unwrap_or(600000u32);
                        let visible_start=((pen.clip_rect().left()-r.left()).max(0.)/px_ms) as u32;
                        let visible_end=(((pen.clip_rect().right()-r.left()).max(0.)/px_ms) as u32).min(total);
                        for ms in (visible_start/tick*tick..=visible_end).step_by(tick as usize) {
                            let x=r.left()+ms as f32*px_ms;
                            pen.line_segment([pos2(x,ruler.bottom()-5.),pos2(x,ruler.bottom())],Stroke::new(1.0_f32,MUTED));
                            let label=if ms<1000 {format!("{ms} ms")} else {format!("{:.2} s",ms as f64/1000.)};
                            pen.text(pos2(x+3.,ruler.top()+2.),Align2::LEFT_TOP,label,mono(9.),MUTED);
                        }
                        let scrub = ui.interact(ruler,ui.id().with("regla"),Sense::click_and_drag()).on_hover_text("Arrastrá la cabeza de reproducción para recorrer el clip en el tiempo.");
                        if (scrub.clicked() || scrub.dragged()) && let Some(pos)=scrub.interact_pointer_pos() {
                            let at=(((pos.x-r.left())/px_ms).max(0.) as u32).min(total-1);
                            let mut start=0;
                            for (i,f) in clip.frames.iter().enumerate() {
                                if at<start+f.duration_ms {self.select(Selection{frame:i,..s});self.elapsed=(at-start) as f64;break;}
                                start+=f.duration_ms;
                            }
                        }
                        for &(tag,lane) in &lanes {
                            let x=r.left()+clip.start_ms(tag.from) as f32*px_ms;
                            let end=r.left()+clip.start_ms(tag.to+1) as f32*px_ms;
                            let top=r.top()+RULER+FRAMES+lane as f32*TRACK;
                            let band=Rect::from_min_max(pos2(x,top+1.),pos2(end.max(x+2.),top+TRACK-1.)).shrink2(vec2(1.,0.));
                            let c=color(&tag.color);
                            pen.rect_filled(band,2,c.gamma_multiply(0.35));
                            pen.line_segment([band.left_top(),band.right_top()],Stroke::new(1.5_f32,c));
                            pen.with_clip_rect(band.intersect(pen.clip_rect())).text(band.left_center()+vec2(5.,0.),Align2::LEFT_CENTER,&tag.name,body(11.),TEXT);
                            let resp=ui.interact(band,ui.id().with(("tag",&tag.name)),Sense::click()).on_hover_text(format!("{} · cuadros {}–{}. Clic para activar el bucle.",tag.name,tag.from+1,tag.to+1));
                            if resp.clicked(){self.session.workspace.active_tag=Some(tag.name.clone());self.select(Selection{frame:tag.from,..s});}
                            if resp.double_clicked(){self.edit_tag(tag);}
                        }
                        let mut start=0;
                        for (i,f) in clip.frames.iter().enumerate() {
                            let x=r.left()+start as f32*px_ms;
                            let w=f.duration_ms as f32*px_ms;
                            let card=Rect::from_min_size(pos2(x,r.top()+RULER),vec2(w,FRAMES));
                            let active=i==s.frame;
                            if active && !ui.is_rect_visible(card) && (self.session.workspace.playing ||
                                ui.input(|i| i.key_pressed(Key::ArrowLeft)||i.key_pressed(Key::ArrowRight)||i.key_pressed(Key::Home)||i.key_pressed(Key::End))) {
                                ui.scroll_to_rect(card,Some(Align::Center));
                            }
                            let col=Rect::from_min_max(card.min,pos2(card.right(),r.bottom()));
                            if ui.is_rect_visible(col) {
                                let face=card.shrink2(vec2(0.8,1.));
                                pen.rect_filled(face,2,if active{SELECTED}else{RAISED});
                                if active {pen.rect_stroke(face,2,Stroke::new(1.3_f32,ACCENT),StrokeKind::Inside);}
                                let p=pen.with_clip_rect(face.intersect(pen.clip_rect()));
                                if w>42. {
                                    let thumb=Rect::from_min_size(face.min+vec2(3.,3.),vec2((w*0.46).min(42.),FRAMES-9.));
                                    checker(&p,thumb,4.);
                                    let tex=self.texture(ctx,&project,Selection{frame:i,..s},0);
                                    sprite(&p,tex,[c.width,c.height],thumb.shrink(2.));
                                    p.text(pos2(thumb.right()+5.,face.center().y-8.),Align2::LEFT_CENTER,format!("{:02}",i+1),bold(13.),if active{ACCENT}else{TEXT});
                                    p.text(pos2(thumb.right()+5.,face.center().y+9.),Align2::LEFT_CENTER,format!("{} ms",f.duration_ms),mono(9.),MUTED);
                                } else if w>16. {p.text(face.center(),Align2::CENTER_CENTER,i+1,mono(10.),TEXT);}
                                let target=Selection{frame:i,..s};
                                let resp=ui.interact(card,ui.id().with(("cuadro",i)),Sense::click_and_drag());
                                accessible(&resp,&format!("Cuadro {}",i+1));
                                let resp=resp.on_hover_text(format!("Cuadro {} · {} ms\nArrastrá para reordenar. Doble clic para editar el tiempo.",i+1,f.duration_ms));
                                if resp.clicked() {self.select(target);}
                                if resp.double_clicked(){self.select(target);self.session.workspace.tab=Tab::Animation;}
                                if resp.drag_started_by(PointerButton::Primary){self.dragged_frame=Some(i);}
                                if self.dragged_frame.is_some() && ui.rect_contains_pointer(card) {
                                    pen.line_segment([card.left_top(),card.left_bottom()],Stroke::new(3.0_f32,ACCENT));
                                    if ui.input(|i|i.pointer.button_released(PointerButton::Primary))
                                        && let Some(from)=self.dragged_frame.take() && from!=i {
                                        self.edit_at(Selection{frame:from,..s},Edit::MoveFrame{to:i});
                                    }
                                }
                                resp.context_menu(|ui| {
                                    ui.strong(format!("{} / {} · Cuadro {}",c.name,clip.name,i+1));ui.separator();
                                    if ui.button("Duplicar cuadro").clicked(){ui.close_menu();self.select(target);self.add_frame(FrameMode::Copy);}
                                    if ui.button("Insertar cuadro vacío").clicked(){ui.close_menu();self.select(target);self.add_frame(FrameMode::Blank);}
                                    if ui.add_enabled(clip.frames.len()>1,Button::new("Eliminar cuadro…")).clicked(){ui.close_menu();self.select(target);self.begin(Kind::RemoveFrame);}
                                });
                                for (row,(j,layer)) in c.layers.iter().enumerate().rev().enumerate(){
                                    let cell=Rect::from_min_size(pos2(x,card.bottom()+tag_height+row as f32*TRACK), vec2(w,TRACK)).shrink(0.7);
                                    if !ui.is_rect_visible(cell){continue;}
                                    let full=f.cels[j].0.chunks_exact(4).any(|px|px[3]>0);
                                    let selected=active && j==s.layer;
                                    pen.rect_filled(cell,2,if selected{SELECTED}else{BG});
                                    if w>9. {
                                        let color=if selected{ACCENT}else{MUTED};
                                        if f.rigs.contains_key(&j) {pen.line_segment([cell.left_top()+vec2(2.,3.),cell.left_top()+vec2(7.,3.)],Stroke::new(2.0_f32,AMBER));}
                                        if full {pen.circle_filled(cell.center(),3.2,if layer.visible{color}else{color.gamma_multiply(0.48)});}else{pen.circle_stroke(cell.center(),3.2,Stroke::new(1.0_f32,color));}
                                    }
                                    let action=ui.interact(cell,ui.id().with(("celda",i,j)),Sense::click())
                                        .on_hover_text(format!("{} · Cuadro {} · {}",layer.name,i+1, if !layer.visible && full{"Con píxeles · Capa oculta"}else if full{"Con píxeles"}else{"Vacío"}));
                                    if action.clicked(){self.select(Selection{frame:i,layer:j,..s});}
                                }
                            }
                            start+=f.duration_ms;
                        }
                        let x=(r.left()+play_ms as f32*px_ms).clamp(r.left()+0.5,r.right());
                        pen.line_segment([pos2(x,r.top()+10.),pos2(x,r.bottom())],Stroke::new(1.2_f32,ACCENT));
                        pen.add(Shape::convex_polygon(vec![pos2(x-4.,r.top()),pos2(x+4.,r.top()),pos2(x+4.,r.top()+5.),pos2(x,r.top()+10.),pos2(x-4.,r.top()+5.)],ACCENT,Stroke::NONE));
                    });
                });
            });
        });
        if ctx.input(|i| i.pointer.any_released() || !i.focused) {
            self.dragged_frame = None;
        }
    }
}

use super::*;

macro_rules! assets {
    ($($name:ident => $file:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
        pub(super) enum Icon { $($name),+ }
        impl Icon {
            fn svg(self)->&'static [u8]{
                match self {$(Self::$name=>include_bytes!(concat!("../../icons/ui/",$file,".svg"))),+}
            }
        }
        #[cfg(test)]
        const ALL:&[Icon]=&[$(Icon::$name),+];
    };
}
assets! {
    Pencil => "pencil",
    Eraser => "eraser",
    Line => "line",
    Rectangle => "rectangle",
    Ellipse => "ellipse",
    Fill => "fill",
    Picker => "picker",
    Select => "select",
    Lasso => "lasso",
    Magic => "magic",
    ColorSelect => "color-select",
    Bone => "bone",
    Hand => "hand",
    Gradient => "gradient",
    Move => "move",
    Plus => "plus",
    Minus => "minus",
    Down => "down",
    Right => "right",
    Save => "save",
    Export => "export",
    Link => "link",
    Undo => "undo",
    Redo => "redo",
    Keys => "keys",
    Eye => "eye",
    EyeOff => "eye-off",
    Grid => "grid",
    Layers => "layers",
    Tuning => "tuning",
    Play => "play",
    Pause => "pause",
    Next => "next",
    Previous => "previous",
    Clip => "clip",
    Base => "base",
    Folder => "folder",
    Project => "project",
    Radial => "radial", Mirror => "mirror", Tile => "tile", Fit=>"fit",ColorPalette=>"palette",
}
impl From<Tool> for Icon {
    fn from(tool: Tool) -> Self {
        match tool {
            Tool::Pencil => Self::Pencil,
            Tool::Eraser => Self::Eraser,
            Tool::Line => Self::Line,
            Tool::Rectangle => Self::Rectangle,
            Tool::Ellipse => Self::Ellipse,
            Tool::Fill => Self::Fill,
            Tool::Picker => Self::Picker,
            Tool::Select => Self::Select,
            Tool::Lasso => Self::Lasso,
            Tool::Magic => Self::Magic,
            Tool::ColorSelect => Self::ColorSelect,
            Tool::Bone => Self::Bone,
            Tool::Hand => Self::Hand,
            Tool::Gradient => Self::Gradient,
            Tool::Move => Self::Move,
        }
    }
}
impl Icon {
    fn raster(self, side: u32) -> ColorImage {
        let tree = resvg::usvg::Tree::from_data(self.svg(), &resvg::usvg::Options::default())
            .expect("SVG incorporado");
        let mut pixmap = resvg::tiny_skia::Pixmap::new(side, side).expect("Tamaño de icono");
        let scale = side as f32 / tree.size().width();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        ColorImage::from_rgba_premultiplied([side as usize; 2], pixmap.data())
    }
    pub(super) fn paint(self, p: &Painter, center: Pos2, size: f32, tint: Color32) {
        let ctx = p.ctx();
        let side = (size * ctx.pixels_per_point()).ceil().clamp(1., 256.) as u32;
        let key = Id::new(("SVG Pixel Craft", self, side));
        let cached = ctx.data(|d| d.get_temp::<TextureHandle>(key));
        let texture = cached.unwrap_or_else(|| {
            let image = ctx.load_texture(
                format!("{self:?} {side}"),
                self.raster(side),
                TextureOptions::LINEAR,
            );
            ctx.data_mut(|d| d.insert_temp(key, image.clone()));
            image
        });
        p.image(
            texture.id(),
            Rect::from_center_size(center, Vec2::splat(size)),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            tint,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_embedded_svg_icons_render_at_two_display_scales() {
        for &icon in ALL {
            for side in [17, 36] {
                let image = icon.raster(side);
                assert!(image.pixels.iter().any(|p| p.a() > 140), "{icon:?}");
                assert!(image.pixels.iter().any(|p| p.a() == 0), "{icon:?}");
            }
        }
    }
}

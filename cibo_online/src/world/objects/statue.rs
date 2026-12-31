use crate::{assets, Object, ObjectProperties, RectExt, RenderContext, Renderable, Sprite, ZOrder};
use alloc::{boxed::Box, vec, vec::Vec};
use monos_gfx::{
    font::{self, Font},
    input::Key,
    text::{Origin, TextWrap},
    ui::{widgets, Direction, MarginMode, UIFrame},
    Color, Framebuffer, FramebufferFormat, Position, Rect,
};

#[derive(Debug)]
pub struct Statue {
    properties: ObjectProperties,
    shadow_data: Vec<u8>,
}

impl Statue {
    pub fn new(position: Position) -> Box<dyn Object> {
        let dimensions = assets().statue.dimensions();

        let hitbox = Rect::new(
            Position::new(0, dimensions.height as i64 - 20),
            Position::from_dimensions(dimensions),
        );

        let bounds = Rect::new(Position::new(0, 0), Position::from_dimensions(dimensions));

        let position =
            position - Position::new(dimensions.width as i64 / 2, dimensions.height as i64);

        let mut shadow_data = vec![
            0;
            assets().statue_shadow.dimensions().width as usize
                * assets().statue_shadow.dimensions().height as usize
                * 4
        ];
        let mut shadow_fb = Framebuffer::new(
            shadow_data.as_mut_slice(),
            assets().statue_shadow.dimensions(),
            FramebufferFormat {
                r_position: 0,
                g_position: 1,
                b_position: 2,
                a_position: Some(3),
                bytes_per_pixel: 4,
                stride: assets().statue_shadow.dimensions().width as u64,
            },
        );
        shadow_fb.draw_img_with_alpha(&assets().statue_shadow, Position::new(0, 0), 127);

        Box::new(Statue {
            properties: ObjectProperties {
                position,
                dimensions,
                rel_hitbox: Some(hitbox),
                rel_bounds: bounds,
                interactable: true,
                override_z: None,
            },
            shadow_data,
        })
    }
}

impl Renderable for Statue {
    type LocalState = ();
    fn render(&mut self, _state: &mut Self::LocalState, camera: Position, ctx: &mut RenderContext) {
        if ctx.stream_mode {
            return;
        }

        let screen_pos = self.properties.position - camera;

        let shadow_fb = Framebuffer::new(
            &mut self.shadow_data,
            assets().statue_shadow.dimensions(),
            FramebufferFormat {
                r_position: 0,
                g_position: 1,
                b_position: 2,
                a_position: Some(3),
                bytes_per_pixel: 4,
                stride: assets().statue_shadow.dimensions().width as u64,
            },
        );

        ctx.fb
            .draw_fb_apply_alpha(&shadow_fb, screen_pos + Position::new(13, 12));
        ctx.fb.draw_img(&assets().statue, screen_pos);
    }
}

impl Object for Statue {
    fn as_sprite(&mut self) -> Sprite<'_> {
        Sprite::Object(self)
    }

    fn properties(&self) -> &ObjectProperties {
        &self.properties
    }

    fn set_position(&mut self, position: Position) {
        self.properties.position = position;
    }

    fn as_any(&self) -> &dyn core::any::Any {
        self
    }
}

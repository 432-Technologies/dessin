use dessin::{
	nalgebra::Rotation2,
	palette::{Srgb, Srgba},
	prelude::*,
};
use iced::{Font, Theme, Widget};
use iced_widget::{button, column, lazy, text};
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
struct Leaf;
impl From<Leaf> for Shape {
	fn from(_: Leaf) -> Self {
		dessin!(
			Curve(
				then = dessin!(Arc(
					start_angle = FRAC_PI_2,
					end_angle = -FRAC_PI_2,
					radius = 20f32,
				)),
				then = dessin!(Arc(
					start_angle = FRAC_PI_2,
					end_angle = -FRAC_PI_2,
					radius = 10f32,
					translate = [0., -10.],
				))
				.as_curve()
				.reversed(),
				then = dessin!(Arc(
					start_angle = -FRAC_PI_2,
					end_angle = FRAC_PI_2,
					radius = 10f32,
					translate = [0., 10.],
				)),
				closed
			) > ()
		)
	}
}

#[derive(Default)]
struct CroixBasque;
impl From<CroixBasque> for Shape {
	fn from(_: CroixBasque) -> Self {
		let color: Srgba = Srgba::<u8>::new(0xE5, 0x0F, 0x0F, 0xFF).into_format();

		dessin!(for n in 0..4 {
			dessin!([Leaf()
				> *(
					translate = [0., 20.],
					rotate = Rotation2::new(n as f32 * FRAC_PI_2),
					fill = color,
				)])
		})
	}
}

fn make_dessin(align: TextAlign, vertical_align: TextVerticalAlign) -> Shape {
	let width = 110.;
	let height = 110.;

	dessin!([
			*Rectangle(
				{ width },
				{ height },
				translate = [width / 2., -height / 2.],
				stroke = (Srgb::new(1., 0., 0.), 1.),
			),
			*TextBox(
				text = "Hello, World!\nThis is a multiline text !\nAnd here is a very long line of text !\nAnd it works with 🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪🫪",
				{ width },
				font_size = 10.,
				{ align },
				{ vertical_align },
				fill = Srgb::new(0., 0., 0.)
			),
			*Circle(radius = 0.5, fill = Srgb::new(0., 0., 1.),),
			CroixBasque(),
		])
}

type State = (Shape, bool);

type Message = ();

fn boot() -> State {
	(make_dessin(TextAlign::Left, TextVerticalAlign::Top), false)
}

fn update(state: &mut State, _message: Message) {
	state.1 = !state.1;
}

fn view(state: &State) -> impl Widget<Message> {
	column![
		text("Dessin"),
		dessin_iced::dessin(state.0.clone()).width(300).height(300),
		button("Toggle theme").on_press(()),
		lazy((), |_| {
			dessin_iced::dessin(|theme: &Theme| {
				let palette = theme.palette();

				let (rect_color, text_color) = if palette.is_dark {
					(Srgba::new(1., 1., 1., 1.), Srgba::new(0., 0., 0., 1.))
				} else {
					(Srgba::new(0., 0., 0., 1.), Srgba::new(1., 1., 1., 1.))
				};

				dessin!([
					*Rectangle(fill = rect_color, height = 20., width = 50.),
					*Text(
						text = "SuperText",
						font_size = 10.,
						fill = text_color,
						align = TextAlign::Center,
					)
				])
			})
			.width(300)
			.height(300)
		})
	]
}

fn theme(state: &State) -> Theme {
	if state.1 {
		Theme::Dark
	} else {
		Theme::Light
	}
}

fn main() {
	let font_bytes = include_bytes!("../../examples/AtkinsonHyperlegibleNextVF-Variable.ttf");
	dessin::font::add_font(font_bytes);
	dessin::font::set_default_font(dessin::font::get("Atkinson Hyperlegible Next VF").unwrap());

	iced::application::<State, Message, Theme, iced::Renderer>(boot, update, view)
		.fonts([font_bytes])
		.font(Font {
			family: iced::font::Family::Name("Atkinson Hyperlegible Mono VF"),
			..iced::Font::DEFAULT
		})
		.theme(theme)
		.run()
		.unwrap();
}

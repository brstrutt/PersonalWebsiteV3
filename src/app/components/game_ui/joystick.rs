use leptos::{html::Div, prelude::*};
use leptos_use_draggable::{Position, UseDraggableOptions, use_draggable_with_options};
use leptos_use_element_size::use_element_size;
use wasmfenbein3d::primitives::point2d::Point2D;

#[component]
pub fn joystick() -> impl IntoView {
    let joystick = NodeRef::<Div>::new();
    let joystick_size = use_element_size(joystick);
    let joystick_border_thickness = 12.0;
    let joystick_centre_x = move || joystick_size.width.get() / 2.0 + joystick_border_thickness;
    let joystick_centre_y = move || joystick_size.height.get() / 2.0 + joystick_border_thickness;

    let wrapper = NodeRef::<Div>::new();
    let wrapper_size = use_element_size(wrapper);
    let joystick_max_reach = move || {
        (wrapper_size.width.get() + wrapper_size.height.get()) / 4.0
    };

    let (dragged_position, set_dragged_position) = signal(Point2D::new(0.0, 0.0));
    let set_joystick_offset = move |position: Position| {
        let converted_position = Point2D::new(position.x, position.y);
        let max_distance = joystick_max_reach();

        if converted_position.length() > max_distance {
            set_dragged_position.set(converted_position.normalise() * max_distance);
        }
        else if converted_position.length() < -max_distance {
            set_dragged_position.set(converted_position.normalise() * -max_distance);
        }
        else {
            set_dragged_position.set(converted_position);
        }
    };

    let joystick_drag_data = use_draggable_with_options(
        joystick,
        UseDraggableOptions::default()
            .initial_value(Position { x: 0.0, y: 0.0})
            .target_offset(move |_| (0.0, 0.0))
            .prevent_default(true)
            .on_start(move |args| {
                set_joystick_offset(args.position);
                true
            })
            .on_move(move |args| {
                set_joystick_offset(args.position);
            })
            .on_end(move |_| {
                set_joystick_offset(Position { x: 0.0, y: 0.0});
            }),
    );


    view! {
        <div class="joystick_wrapper" node_ref=wrapper>
            <div
                class="joystick"
                node_ref=joystick
                style:border-width=move || format!("{}px", joystick_border_thickness)
                style:transform=move || {
                    let transform = if joystick_drag_data.is_dragging.get() {
                        (
                            dragged_position.get().x - joystick_centre_x(),
                            dragged_position.get().y - joystick_centre_y(),
                        )
                    } else {
                        (-joystick_centre_x(), -joystick_centre_y())
                    };
                    format!("translate({}px, {}px)", transform.0 as i32, transform.1 as i32)
                }
            />
        </div>
    }
}

use leptos::{html::Div, prelude::*};
use leptos_use_draggable::{Position, UseDraggableOptions, use_draggable_with_options};
use leptos_use_element_size::use_element_size;

#[component]
pub fn joystick() -> impl IntoView {
    let joystick = NodeRef::<Div>::new();
    let joystick_size = use_element_size(joystick);
    let joystick_border_thickness = 12.0;
    let joystick_centre_x = move || joystick_size.width.get() / 2.0 + joystick_border_thickness;
    let joystick_centre_y = move || joystick_size.height.get() / 2.0 + joystick_border_thickness;

    let wrapper = NodeRef::<Div>::new();

    let (dragged_position, set_dragged_position) = signal(Position { x: -joystick_centre_x(), y: -joystick_centre_y()});
    let joystick_drag_data = use_draggable_with_options(
        joystick,
        UseDraggableOptions::default()
            .initial_value(Position { x: -joystick_centre_x(), y: -joystick_centre_y()})
            .target_offset(move |_| (-joystick_centre_x(), -joystick_centre_y()))
            .prevent_default(true)
            .on_start(move |args| {
                set_dragged_position.set(args.position);
                true
            })
            .on_move(move |args| {
                set_dragged_position.set(args.position);
            })
            .on_end(move |_| {
                set_dragged_position.set(Position { x: -joystick_centre_x(), y: -joystick_centre_y()});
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
                        (dragged_position.get().x, dragged_position.get().y)
                    } else {
                        (-joystick_centre_x(), -joystick_centre_y())
                    };
                    format!("translate({}px, {}px)", transform.0 as i32, transform.1 as i32)
                }
            />
        </div>
    }
}

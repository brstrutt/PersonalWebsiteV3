use leptos::{html::Div, prelude::*};
use leptos_use_element_size::use_element_size;

#[component]
pub fn joystick() -> impl IntoView {
    let joystick = NodeRef::<Div>::new();
    let joystick_size = use_element_size(joystick);
    let joystick_border_thickness = 12.0;
    let joystick_centre_x = move || joystick_size.width.get() / 2.0 + joystick_border_thickness;
    let joystick_centre_y = move || joystick_size.height.get() / 2.0 + joystick_border_thickness;

    let wrapper = NodeRef::<Div>::new();
    let (joystick_offset, _) = signal((0.0, 0.0));


    view! {
        <div class="joystick_wrapper" node_ref=wrapper>
            <div
                class="joystick"
                node_ref=joystick
                style:border-width=move || format!("{}px", joystick_border_thickness)
                style:transform=move || {
                    format!(
                        "translate({}px, {}px)",
                        (joystick_offset.get().0 - joystick_centre_x()) as i32,
                        (joystick_offset.get().1 - joystick_centre_y()) as i32,
                    )
                }
            />
        </div>
    }
}

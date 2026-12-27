use crate::android::component::GlobalBackHandler;
use crate::components::navbar::*;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Header() -> Element {
    rsx! {
        GlobalBackHandler { }

        div {
            class: "flex flex-row mx-auto justify-center",

            Navbar {
                NavbarItem {
                    index: 0usize,
                    value: "brew".to_string(),
                    to: Route::Brew {  },
                    active_class: "font-bold",
                    "Brew"
                }

                NavbarItem {
                    index: 1usize,
                    value: "home".to_string(),
                    to: Route::Home {  },
                    active_class: "font-bold",
                    "Home"
                }

                NavbarItem {
                    index: 2usize,
                    value: "my_coffee".to_string(),
                    to: Route::MyCoffee {  },
                    active_class: "font-bold",
                    "My Coffee"
                }
            }
        }

        div {
            class: "flex flex-row mx-auto",

            Outlet::<Route> {}
        }
    }
}

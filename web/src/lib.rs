use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

/// A function that creates a new `Post` and then alerts the author's name.
#[wasm_bindgen]
pub fn greet() {
    let greet = "hello";
    alert(greet);
}

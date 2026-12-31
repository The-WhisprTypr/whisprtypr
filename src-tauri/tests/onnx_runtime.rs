//! Parakeet needs an ONNX Runtime at least as new as the API version `ort` is built for. With an
//! older library the app starts fine and then aborts when the model is loaded.

#[test]
fn the_linked_onnx_runtime_is_new_enough() {
    ort::session::Session::builder().expect("ONNX Runtime could not be initialised");
}

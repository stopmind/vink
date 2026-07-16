use vink::context::GpuContext;

fn main() {
    GpuContext::with_first_adapter().unwrap();
}
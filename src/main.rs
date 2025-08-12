use wasmtime::{
    Config, Engine, Store,
    component::{Component, HasSelf, Linker},
};
use wasmtime_wasi::{
    p2::{add_to_linker_sync, IoView, WasiCtx, WasiCtxBuilder, WasiView}, ResourceTable
};

use crate::bindings::{App, testing::app::types::Message};

mod bindings {
    wasmtime::component::bindgen!({});
}

struct Myhost {
    wasi: WasiCtx,
    table: ResourceTable,
}

impl IoView for Myhost {
    fn table(&mut self) -> &mut ResourceTable {
        &mut self.table
    }
}

impl WasiView for Myhost {
    fn ctx(&mut self) -> &mut WasiCtx {
        &mut self.wasi
    }
}

impl bindings::testing::app::types::HostMessage for Myhost {
    #[doc = " clone the message"]
    fn clone(
        &mut self,
        self_: wasmtime::component::Resource<Message>,
    ) -> wasmtime::component::Resource<Message> {
        // what do i put here
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<Message>) -> wasmtime::Result<()> {
        // what do i put here
    }
}
impl bindings::testing::app::types::Host for Myhost {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Construct the wasm engine with async support enabled.
    let engine = Engine::new(Config::new().wasm_component_model(true))?;

    let mut linker = Linker::new(&engine);
    App::add_to_linker::<_, HasSelf<_>>(&mut linker, |s| s)?;
    add_to_linker_sync(&mut linker)?;

    // Add capabilities (e.g. filesystem access) to the WASI preview2 context
    // here. Here only stdio is inherited, but see docs of `WasiCtxBuilder` for
    // more.
    let wasi_ctx = WasiCtxBuilder::new().inherit_stdio().build();

    let mut store = Store::new(
        &engine,
        Myhost {
            wasi: wasi_ctx,
            table: ResourceTable::new(),
        },
    );

    // Create our component and call our generated host function.
    let component = Component::from_file(&engine, "target/wasm32-wasip2/debug/plugin.wasm")?;
    let app = App::instantiate(&mut store, &component, &linker)?;

    Ok(())
}

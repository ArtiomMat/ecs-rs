pub use loader::*;
pub use shared_loader::*;

mod loader;
mod shared_loader;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_immediately_dropped() {
        // Because the first one is immediately dropped it causes a bug

        // loader.load::<String>("mesh/null3");
        // let asset = loader.load::<String>("Cargo.lock");
        // loader.load::<String>("mesh/null2");
        // let v = asset.get();
        // log::info!("Asset before waiting: {:?}", v);
        // let v = asset.wait();
        // log::info!("Asset after waiting: {:?}", v);
    }
}

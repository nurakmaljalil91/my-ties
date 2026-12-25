use std::{env, fs};

use my_ties_api::ApiDoc;
use utoipa::OpenApi;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = ApiDoc::openapi().to_pretty_json()?;
    if let Some(output_path) = env::args().nth(1) {
        fs::write(&output_path, format!("{json}\n"))?;
    } else {
        println!("{json}");
    }
    Ok(())
}

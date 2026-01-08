use crs_definitions::Def;
use wasm_bindgen::JsValue;

pub fn get_proj_definition(code: &str) -> Result<Def, JsValue> {
    match code {
        "EPSG:5255" => Ok(crs_definitions::EPSG_5255),
        _ => Err(JsValue::from_str(&format!("Invalid CRS {}", code))),
    }
}

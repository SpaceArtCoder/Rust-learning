use serde::Deserialize;
use std::env;
use std::error::Error;

#[derive(Deserialize)]
struct ResponseData {
    #[serde(rename = "translatedText")]
    translated_text : String,
}


fn main() {

}



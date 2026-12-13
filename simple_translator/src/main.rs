use serde::Deserialize;
use std::env;
use std::error::Error;

#[derive(Deserialize)]
struct ResponseData {
    #[serde(rename = "translatedText")]
    translated_text : String,
}

#[derive(Deserialize)]
struct ApiResponse {
    #[serde(rename = "responseData")]
    response_data: ResponseData,
}

fn translate(text: &str, source: &str, target: &str) -> Result<String, Box<dyn Error>> {
    let langpair = format!("{source}|{target}");
    let body : ApiResponse = ureq::get("https://api.mymemory.translated.net/get")
    .query("q", text)
    .query("langpair", &langpair)
    .call()?
    .into_json()?;

    Ok(body.response_data.translated_text)

}




fn main() {

}
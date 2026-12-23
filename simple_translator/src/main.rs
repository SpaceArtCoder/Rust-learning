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

fn parse_args() -> Result<(String, String, String), &'static str> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut from = "en".to_string();
    let mut to = "ru".to_string();
    let mut words = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--from" => {
                i += 1;
                from = args.get(i).ok_or("Missing value after --from")?.clone();
            }
            "--to" => {
                i += 1;
                to = args.get(i).ok_or("Missing value after --to")?.clone();
            }
            arg if arg.starts_with('-') => return Err("Unknown flag"),
            _ => words.push(args[i].clone()),
        }
        i += 1;
    }

    if words.is_empty() {
        return Err("Usage: rust-translate [--from en] [--to ru] <text to translate>");
    }

    Ok((from, to, words.join(" ")))

}


fn main() {

}

use reqwest;
use reqwest::header::USER_AGENT;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    issuance_time : String,
    product_text : String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let user = "(Bennett's Query, @bennettdiamond.cloud)";

    let host = "https://api.weather.gov";
    let station = "SEW";
    let ftype = "AFD";

    let url = format!("{}/products/types/{}/locations/{}/latest", host, ftype, station);
    println!("Getting data for {} at {}:", station, url);

    let response = reqwest::blocking::Client::new()
                                                        .get(url)
                                                        .header(USER_AGENT, user) // API won't work unless 
                                                        .send()?;
    
    if response.status().is_success() {

        let res = response.text()?;
        let content: Payload = serde_json::from_str(&res).unwrap();
        
        println!("Forecast issued at: {}", content.issuance_time);
        println!("{}", content.product_text);
        println!("You're welcome, me.");

    } else {
        println!("Failed on {} error", response.status());
    }

    Ok(())
}

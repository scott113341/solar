use serde::Deserialize;

#[derive(Deserialize)]
pub struct IpLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub city: String,
    pub region: String,
}

/// The subset of ipinfo.io's response that we use.
#[derive(Deserialize)]
struct IpInfoResponse {
    /// Latitude and longitude as a single `"lat,lng"` string.
    loc: String,
    city: String,
    region: String,
}

/// Look up the machine's approximate latitude/longitude via IP geolocation.
///
/// Tries ipinfo.io first, and falls back to ipapi.co if that fails.
pub fn geolocate() -> Result<IpLocation, Box<dyn std::error::Error>> {
    geolocate_ipinfo().or_else(|ipinfo_err| {
        geolocate_ipapi().map_err(|ipapi_err| {
            format!("ipinfo.io failed ({ipinfo_err}), and ipapi.co failed ({ipapi_err})").into()
        })
    })
}

fn geolocate_ipinfo() -> Result<IpLocation, Box<dyn std::error::Error>> {
    let resp: IpInfoResponse = ureq::get("https://ipinfo.io/json")
        .call()?
        .into_body()
        .read_json()?;
    let (latitude, longitude) = parse_loc(&resp.loc)?;
    Ok(IpLocation {
        latitude,
        longitude,
        city: resp.city,
        region: resp.region,
    })
}

fn geolocate_ipapi() -> Result<IpLocation, Box<dyn std::error::Error>> {
    // A rate-limited response has no coordinates, so it fails to parse and counts as an error.
    let loc: IpLocation = ureq::get("https://ipapi.co/json/")
        .call()?
        .into_body()
        .read_json()?;
    Ok(loc)
}

/// Parse ipinfo.io's `"lat,lng"` location string.
fn parse_loc(loc: &str) -> Result<(f64, f64), Box<dyn std::error::Error>> {
    let (lat, lng) = loc
        .split_once(',')
        .ok_or_else(|| format!("Unexpected location format: {loc:?}"))?;
    Ok((lat.trim().parse()?, lng.trim().parse()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_loc_valid() {
        assert_eq!(
            parse_loc("37.2753,-107.8801").unwrap(),
            (37.2753, -107.8801)
        );
        assert_eq!(
            parse_loc("-33.8688, 151.2093").unwrap(),
            (-33.8688, 151.2093)
        );
    }

    #[test]
    fn parse_loc_invalid() {
        assert!(parse_loc("").is_err());
        assert!(parse_loc("37.2753").is_err());
        assert!(parse_loc("north,west").is_err());
    }
}

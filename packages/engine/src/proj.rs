use crate::geometry::point::Point;
use proj4rs::proj::Proj;

pub fn get_proj_definition(code: &str) -> Result<Proj, &str> {
    match code {
        "EPSG:5254" => Ok(Proj::from_proj_string("+proj=tmerc +lat_0=0 +lon_0=30 +k=1 +x_0=500000 +y_0=0 +ellps=GRS80 +towgs84=0,0,0,0,0,0,0 +units=m +no_defs +type=crs").unwrap()),
        "EPSG:2320" => Ok(Proj::from_proj_string("+proj=tmerc +lat_0=0 +lon_0=30 +k=1 +x_0=500000 +y_0=0 +ellps=intl +towgs84=-84.1,-101.8,-129.7,0,0,0.468,1.05 +units=m +no_defs").unwrap()),
        _ => Err("Invalid CRS"),
    }
}

pub fn transform(from: &str, to: &str, points: &mut Point) {
    let from_crs = get_proj_definition(from).unwrap();
    let to_crs = get_proj_definition(to).unwrap();

    proj4rs::transform::transform(&from_crs, &to_crs, points).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform() {
        let mut point = Point::new(413812.50, 4542152.00, 0.0);
        transform("EPSG:5254", "EPSG:2320", &mut point);
        assert_eq!(point.x, 413846.8579534174);
        assert_eq!(point.y, 4542338.152722562);
    }
}

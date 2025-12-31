//! 数据集，tle 等格式
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct SatelliteData {
    pub tles: Vec<TLE>,
}

#[derive(Clone, Debug)]
pub struct TLE {
    pub name: String,
    pub line1: String,
    pub line2: String,
}

pub fn load_samples() -> Vec<TLE> {
    vec![
        TLE {
            name: "ISS (ZARYA)".to_string(),
            line1: "1 25544U 98067A   23345.42438509  .00016912  00000-0  30569-3 0  9993".to_string(),
            line2: "2 25544  51.6415 161.8339 0005420 328.8613 132.1896 15.49547192429126".to_string(),
        },
        TLE {
            name: "TIANGONG".to_string(),
            line1: "1 48274U 21035A   23345.56789123  .00023456  00000-0  12345-3 0  9991".to_string(),
            line2: "2 48274  41.4702 210.1234 0003456 123.4567 234.5678 15.67890123123456".to_string(),
        },
        // 可以添加更多卫星
        TLE {
            name: "HST".to_string(),
            line1: "1 20580U 90037B   23344.12345678  .00001234  00000-0  12345-4 0  9999".to_string(),
            line2: "2 20580  28.4690 123.4567 0001234  45.6789 314.3210 15.01234567123456".to_string(),
        },
    ]
}
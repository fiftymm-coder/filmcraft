use filmcraft_geom::Vec2;
use filmcraft_project::TrackMethod;
use filmcraft_render::track::{Gray, Prepared, track_step};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    let w: usize = args[2].parse().unwrap();
    let h: usize = args[3].parse().unwrap();
    let data = std::fs::read(path).unwrap();
    let nfr = data.len() / (w * h);
    let region = vec![
        Vec2::new(8.0, 8.0),
        Vec2::new(w as f64 - 8.0, 8.0),
        Vec2::new(w as f64 - 8.0, h as f64 - 8.0),
        Vec2::new(8.0, h as f64 - 8.0),
    ];
    let mut prev: Option<Prepared> = None;
    for i in 0..nfr {
        let slice = &data[i * w * h..(i + 1) * w * h];
        let px: Vec<f32> = slice.iter().map(|&v| v as f32 / 255.0).collect();
        let cur = Prepared::new(Gray::new(w, h, px));
        if let Some(p) = &prev {
            match track_step(p, &cur, &region, TrackMethod::PositionScaleRotation) {
                Some(step) => {
                    let t = step.transform;
                    println!("{:.9} {:.9} {:.9} {:.9} {:.9} {:.9} {} {} {}", t.a, t.b, t.c, t.d, t.e, t.f, step.features, step.tracked, step.inliers);
                }
                None => println!("none"),
            }
        }
        prev = Some(cur);
    }
}

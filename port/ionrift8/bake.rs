//! Construction des tuiles de décor dans la chaîne Rust.
use ir68_3d::{
    projection_batch::project_many,
    tiles::{fix, sprite},
};
use ir68_tube::{sin, View};
use std::{collections::HashMap, fs};
type P = (i32, i32);
struct Sheet {
    w: i32,
    h: i32,
    data: Vec<u8>,
}
impl Sheet {
    fn new(w: i32, h: i32, c: u8) -> Self {
        Self {
            w,
            h,
            data: vec![c; (w * h) as usize],
        }
    }
    fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.data[(y * self.w + x) as usize] = c;
        }
    }
    fn poly(&mut self, p: &[P], c: u8) {
        let lo = p.iter().map(|p| p.1).min().unwrap().max(0);
        let hi = p.iter().map(|p| p.1).max().unwrap().min(self.h);
        for y in lo..hi {
            let mut xs = [0; 32];
            let mut n = 0;
            let mut a = *p.last().unwrap();
            for &b in p {
                if (a.1 > y) != (b.1 > y) {
                    let (l, r) = if a.1 < b.1 { (a, b) } else { (b, a) };
                    let x = l.0 * 256 + (2 * (y - l.1) + 1) * (r.0 - l.0) * 128 / (r.1 - l.1);
                    xs[n] = ((x + 128) >> 8).clamp(0, self.w);
                    n += 1;
                }
                a = b;
            }
            xs[..n].sort_unstable();
            for pair in xs[..n].chunks_exact(2) {
                self.data[(y * self.w + pair[0]) as usize..(y * self.w + pair[1]) as usize].fill(c)
            }
        }
    }
    fn tiles(&self, mut output: impl FnMut([u8; 256])) {
        for x in (0..self.w).step_by(16) {
            for y in (0..self.h).step_by(16) {
                output(std::array::from_fn(|i| {
                    self.data[((y + i as i32 / 16) * self.w + x) as usize + i % 16]
                }))
            }
        }
    }
    fn emit(&self, c: &mut Vec<u8>) {
        self.tiles(|tile| c.extend(sprite(&tile).unwrap()))
    }
}
fn ring(view: View, p: u16, z: u16) -> [P; 32] {
    // Col évasé à proximité des deux seuils. La forme est fixée dans le monde.
    let flare = junction::lip(p, z);
    let mut points = [[0; 3]; 32];
    for j in 0..32 {
        let a = j as i16 * 2;
        let [x, y] = view.axis(z);
        points[j] = [
            x + sin(a) as i32 * (92 + flare * 34 / 256),
            y - (sin(a + 16) as i32 * (86 + flare * 34 / 256)).min(junction::floor(p, z)),
            (z as i32) << 9,
        ];
    }
    let mut out = [0; 32];
    assert!(project_many::<160, 100>(&points, &mut out));
    out.map(|v| ((v >> 16) as i16 as i32, v as i16 as i32))
}
fn tube(im: &mut Sheet, v: View, p: u16, near: u16, far: u16) {
    let mut prev = ring(v, p, far);
    let mut z = far - 1;
    while z > near {
        let end = z;
        z = z.saturating_sub((z + 64 + p) % 128).max(near);
        let step = if end < 224 { 32 } else { 64 };
        z = z.max(end / step * step);
        let r = ring(v, p, z);
        for j in 0..32 {
            let k = (j + 1) & 31;
            let s = j.min(31 - j);
            let shade = 1
                + ((15 - s.min(15)) * 5 / 12).min(5) as u8
                + if ((end + 64 + p) / 128) & 1 == 1 {
                    6
                } else {
                    0
                };
            im.poly(&[prev[j], prev[k], r[k], r[j]], shade);
        }
        prev = r;
        if z == near {
            break;
        }
        z -= 1;
    }
}
// La géométrie de la voie reste indépendante des joints de couleur en mouvement.
// Subdivision fixe en profondeur, avec les deux bornes du portail comme plans de coupe.
fn road(im: &mut Sheet, v: View, p: u16, near: u16, far: u16) {
    let edge = |z| junction::lane(v, p, z);
    let mut z = far.min(1920);
    let mut last = edge(z);
    while z > near {
        let gap = if z > 512 {
            64
        } else if z > 192 {
            32
        } else {
            8
        };
        z = (((z - 1) / gap) * gap).max(near);
        let r = edge(z);
        im.poly(&[last[0], last[1], r[1], r[0]], 14);
        last = r;
    }
}
mod junction;
mod marquee;
mod panorama;
mod shuttle;
mod viaduct;
fn scene(path: u16, v: View) -> Sheet {
    let t = path >> 5;
    let mut im = junction::shell(v, path);
    if (136..151).contains(&t) {
        let z = 256 + ((4832 - path) * 15 >> 4);
        let (x, y) = ring(v, path, z)[0];
        let glyphs: [u16; 7] = [
            0b111100100100111,
            0b010101111101101,
            0b101101101101111,
            0b111010010010010,
            0b111010010010111,
            0b111101101101111,
            0b101111111111101,
        ];
        for (j, bits) in glyphs.iter().enumerate() {
            let dx = j as i32 * 4 - 13;
            for i in 0..15 {
                if bits & (1 << (14 - i)) != 0 {
                    im.put(x + dx + i % 3, y - 34 + i / 3 + dx * dx / 60, 15);
                }
            }
        }
    }
    im
}
mod art;
mod gantry;
mod gates;
mod guide_bake;
mod pulse;
mod settings;
fn muzzle(a: i16) -> [i16; 2] {
    // Bord avant de la tourelle, même rotation Q8 que dans art::ship.
    let angle = a as f64 * std::f64::consts::PI / 128.;
    let c = (angle.cos() * 256.).round() as i32;
    let s = (angle.sin() * 256.).round() as i32;
    [
        (((-31 * s + 128) >> 8) * 192) as i16,
        (((31 * c + 128) >> 8) * 192) as i16,
    ]
}
fn check_beam(
    camera: &[([i16; 4], View); 832],
    pilots: &[[i16; 4]; 129],
    light: &[[i16; 2]; 832],
    tips: &[[i16; 2]; 129],
) {
    let mut peaks = [[0i16; 2]; 10];
    let mut count = 0;
    for (i, &(_, view)) in camera.iter().enumerate() {
        let open = light[i][0];
        for mirror in [false, true] {
            let mut v = view;
            if mirror {
                v.yaw = -v.yaw;
            }
            for &[x, y, dy, roll] in pilots {
                let pose = (64 + ((roll * (256 - open) + 128) >> 8)) as usize;
                let [tx, ty] = tips[pose];
                let ox = x as i32 + tx as i32;
                let oy = y as i32 + ((dy as i32 * open as i32) >> 8) + ty as i32 - 5120;
                for age in 0..10 {
                    let (z, dz) = pulse::depths(age);
                    let pts: [[i32; 3]; 7] =
                        std::array::from_fn(|k| pulse::point(v, ox, oy, z + dz * k as u16));
                    let mut xy = [0; 7];
                    assert!(project_many::<160, 100>(&pts, &mut xy));
                    for pair in xy.windows(2) {
                        let dx = ((pair[1] >> 16) as i16 - (pair[0] >> 16) as i16).abs();
                        let dy = (pair[1] as i16 - pair[0] as i16).abs();
                        let m = &mut peaks[age as usize];
                        m[0] = m[0].max(dx);
                        m[1] = m[1].max(dy);
                    }
                    count += 1;
                }
            }
        }
    }
    println!("Tirs : {count} trajectoires. Pas maximum par âge {peaks:?}");
    assert!(peaks.iter().flatten().all(|&d| d <= ir68_beam::LIMIT));
}
mod course;
fn main() {
    gantry::validate();
    let mut flags = Vec::<u16>::new();
    let cameras: [[([i16; 4], View); 832]; 4] = std::array::from_fn(|level| {
        let camera: [([i16; 4], View); 832] = std::array::from_fn(|i| {
            let path = (i * 8192 + 416) / 832;
            let base = (path >> 5) as u16;
            // Pondération locale, continue aux clés. Le virage et la pente
            // sont tirés de la même table pour le décor et les mobiles.
            let mut v = View::at(base);
            let [yaw, pitch] = course::key(level, path as u16);
            v.yaw = yaw;
            v.pitch = pitch;
            ([v.yaw, v.pitch, v.flat, v.section as i16], v)
        });
        camera
    });
    let steer: [[i16; 4]; 129] = std::array::from_fn(|i| {
        let a = i as f64 - 64.;
        let rad = a * std::f64::consts::PI / 128.;
        let r = a.abs();
        // La position glisse en continu dans le méplat. Rayon réduit
        // progressivement en remontant le long de la paroi.
        let radius = 39. - 10.5 * ((r - 12.) / 34.).clamp(0., 1.);
        let x = radius * 512. * rad.sin();
        let fy = 31. * 512.;
        let y = 5120. - (39. * 512. * rad.cos()).min(fy) - 768. + (r - 16.).max(0.) * 54.25;
        let dy = 5120. - fy - 768. - y;
        let roll = ((r - 16.) * 1.5).clamp(0., 64.) * a.signum();
        [
            x.round() as i16,
            y.round() as i16,
            dy.round() as i16,
            roll.round() as i16,
        ]
    });
    let lens: Vec<_> = cameras.iter().flatten().map(|c| c.0).collect();
    let light: [[i16; 2]; 832] = std::array::from_fn(|i| {
        let p = ((i * 8192 + 416) / 832) as i32;
        let open = ir68_portal::smooth(p, 5248, 5760).min(256 - ir68_portal::smooth(p, 7296, 7808));
        let sun = ir68_portal::smooth(p, 5430, 5740).min(256 - ir68_portal::smooth(p, 7520, 7790));
        let sun = sun.min(viaduct::daylight(p));
        [open as i16, ((sun * 7 + 128) >> 8) as i16]
    });
    let tips: [[i16; 2]; 129] = std::array::from_fn(|i| muzzle(i as i16 - 64));
    for cam in &cameras {
        check_beam(cam, &steer, &light, &tips);
    }
    let mut trace = String::from("sector;phase;m;yaw;pitch\n");
    for (i, c) in lens.iter().enumerate() {
        trace += &format!(
            "{};{};{:.3};{};{}\n",
            1 + i / 832,
            i % 832,
            i as f64 * 4096. / 832.,
            c[0],
            c[1]
        );
    }
    fs::write("traces.csv", trace).unwrap();
    fs::write(
        "motion.rs",
        format!("const TIPS:[[i16;2];129]={tips:?};\nconst CAMERA:[[i16;4];3328]={lens:?};\nconst PILOT:[[i16;4];129]={steer:?};\nconst LIGHT:[[i16;2];832]={light:?};\n"),
    )
    .unwrap();
    fs::write("guide.rs", guide_bake::build()).unwrap();
    let mut c = vec![0; 128];
    art::build(&mut c);
    assert_eq!(c.len() / 128, 33139);
    shuttle::emit(&mut c);
    assert_eq!(c.len() / 128, 33139 + 3072);
    let mut asphalt = Vec::new();
    let mut aprons = Vec::new();
    let mut apron_dict = HashMap::<[u8; 256], u16>::new();
    let mut dict = HashMap::<[u8; 256], u16>::new();
    let mut map = Vec::new();
    for (stage, camera) in cameras.into_iter().enumerate() {
        for (p, (_, v)) in camera.into_iter().enumerate() {
            let bank = if stage == 0 {
                usize::from(p >= 416)
            } else {
                stage + 1
            };
            if (p == 416 && stage == 0) || (p == 0 && stage > 0) {
                dict.clear();
                println!(
                    "Bloc {bank} : {} tuiles dans le bloc précédent",
                    c.len() / 128 - 65536 * (bank - 1)
                );
                assert!(c.len() <= bank * 8388608);
                c.resize(bank * 8388608, 0);
            }
            let path = ((p * 8192 + 416) / 832) as u16;
            let mut im = scene(path, v);
            let gate = gantry::draw(&mut im, v, path, stage);
            flags.push(if gate {
                ((32 + stage as u16) << 8) | 80
            } else {
                ((((stage + 1) % 4 + 1) as u16) << 8) | ((bank as u16) << 4)
            });
            let mut intern = |tile: [u8; 256]| {
                *dict.entry(tile).or_insert_with(|| {
                    let id =
                        u16::try_from(c.len() / 128 - bank * 65536).expect("bloc graphique plein");
                    c.extend(sprite(&tile).unwrap());
                    id
                })
            };
            if p >= 448 && stage > 0 && p < 552 {
                junction::outside(v, path).tiles(|tile| {
                    let id = *apron_dict.entry(tile).or_insert_with(|| {
                        let n = u16::try_from(aprons.len() / 128).unwrap();
                        aprons.extend(sprite(&tile).unwrap());
                        n
                    });
                    asphalt.extend(id.to_be_bytes());
                });
            }
            if p >= 448 && stage == 0 {
                junction::outside(v, path).tiles(|tile| asphalt.extend(intern(tile).to_be_bytes()));
            }
            if gate {
                im.tiles(|tile| {
                    let id = *apron_dict.entry(tile).or_insert_with(|| {
                        let n = u16::try_from(aprons.len() / 128).expect("banc des stations plein");
                        aprons.extend(sprite(&tile).unwrap());
                        n
                    });
                    map.extend(id.to_be_bytes());
                });
            } else {
                im.tiles(|tile| map.extend(intern(tile).to_be_bytes()));
            }
        }
        if stage == 0 {
            panorama::bake(&mut c);
        }
    }
    assert_eq!(asphalt.len(), (384 + 3 * 104) * 240);
    fs::write("road.bin", asphalt).unwrap();
    let peak = ir68_portal::peak(
        224,
        &[(0, 96, 20), (96, 192, 20), (0, 192, 20), (-72, 224, 55)],
    );
    assert!(peak <= 96);
    assert_eq!(viaduct::daylight(6300), 0);
    assert_eq!(viaduct::daylight(7064), 0);
    assert_eq!(viaduct::daylight(6650), 256);
    println!("Plafond conservateur {peak} colonnes par ligne");
    assert_eq!(map.len(), 3328 * 480);
    fs::write("mesh.bin", &map[..1248 * 480]).unwrap();
    fs::write("second.bin", &map[1248 * 480..]).unwrap();
    println!("Fin du banc C à {} tuiles", c.len() / 128);
    assert!(c.len() <= 41943040);
    c.resize(41943040, 0);
    println!("Stations et chaussée : {} tuiles", aprons.len() / 128);
    fs::write("attrs.rs", format!("static ATTRS:[u16;3328]={flags:?};")).unwrap();
    c.extend(aprons);
    assert!(c.len() <= 50331648);
    c.resize(50331648, 0);
    fs::write("c1.bin", c).unwrap();
}

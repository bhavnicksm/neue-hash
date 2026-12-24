mod bezier;
mod glyphs;
mod pixel;
mod proof;
mod superfamily;
mod ttf;

use glyphs::build_master_glyphs;
use proof::render_proof_sheet;
use std::fs;
use superfamily::{build_pixel_master, build_sans_glyphs, build_serif_glyphs};
use ttf::{build_variable_ttf, AxisSpec, FontSpec, Master};

fn main() {
    let out_dir = "../fonts";
    let proof_dir = "../proofs";
    fs::create_dir_all(out_dir).expect("create fonts dir");
    fs::create_dir_all(proof_dir).expect("create proofs dir");

    // Weight masters: Light (300), Regular (400 = default), Bold (700)
    let (lv, lh) = (56.0, 49.0);
    let (rv, rh) = (78.0, 69.0);
    let (bv, bh) = (132.0, 114.0);

    // 1. Neue Hash Mono [wght]
    let mono_light = build_master_glyphs(lv, lh);
    let mono_reg = build_master_glyphs(rv, rh);
    let mono_bold = build_master_glyphs(bv, bh);

    // Render proof sheets for visual glyph-by-glyph audit
    let upper: Vec<&str> = vec![
        "A","B","C","D","E","F","G","H","I","J","K","L","M",
        "N","O","P","Q","R","S","T","U","V","W","X","Y","Z",
    ];
    let lower: Vec<&str> = vec![
        "a","b","c","d","e","f","g","h","i","j","k","l","m",
        "n","o","p","q","r","s","t","u","v","w","x","y","z",
    ];
    let nums: Vec<&str> = vec![
        "zero","one","two","three","four","five","six","seven","eight","nine",
        "numbersign","arrow_right","fat_arrow","strict_not_equal","pipe_greater",
    ];
    render_proof_sheet(&mono_reg, &upper, 13, &format!("{proof_dir}/mono_upper.png"));
    render_proof_sheet(&mono_reg, &lower, 13, &format!("{proof_dir}/mono_lower.png"));
    render_proof_sheet(&mono_reg, &nums, 5, &format!("{proof_dir}/mono_nums.png"));

    let mono_ttf = build_variable_ttf(FontSpec {
        family: "Neue Hash Mono",
        ps_name: "NeueHash-Mono",
        is_fixed_pitch: true,
        axis: AxisSpec { tag: "wght", name: "Weight", min: 300.0, default: 400.0, max: 700.0 },
        default_master: mono_reg,
        delta_masters: vec![
            Master { norm: -1.0, region: None, glyphs: mono_light },
            Master { norm: 1.0, region: None, glyphs: mono_bold },
        ],
        include_ligatures: true,
    });
    fs::write(format!("{out_dir}/NeueHash-Mono[wght].ttf"), &mono_ttf).unwrap();
    println!("Built Neue Hash Mono   -> NeueHash-Mono[wght].ttf ({} B)", mono_ttf.len());

    // 2. Neue Hash Sans [wght]
    let sans_ttf = build_variable_ttf(FontSpec {
        family: "Neue Hash Sans",
        ps_name: "NeueHash-Sans",
        is_fixed_pitch: false,
        axis: AxisSpec { tag: "wght", name: "Weight", min: 300.0, default: 400.0, max: 700.0 },
        default_master: build_sans_glyphs(rv, rh),
        delta_masters: vec![
            Master { norm: -1.0, region: None, glyphs: build_sans_glyphs(lv, lh) },
            Master { norm: 1.0, region: None, glyphs: build_sans_glyphs(bv, bh) },
        ],
        include_ligatures: false,
    });
    fs::write(format!("{out_dir}/NeueHash-Sans[wght].ttf"), &sans_ttf).unwrap();
    println!("Built Neue Hash Sans   -> NeueHash-Sans[wght].ttf ({} B)", sans_ttf.len());

    // 3. Neue Hash Serif [wght]
    let serif_reg = build_serif_glyphs(rv, rh);
    render_proof_sheet(&serif_reg, &upper, 13, &format!("{proof_dir}/serif_upper.png"));
    let serif_ttf = build_variable_ttf(FontSpec {
        family: "Neue Hash Serif",
        ps_name: "NeueHash-Serif",
        is_fixed_pitch: false,
        axis: AxisSpec { tag: "wght", name: "Weight", min: 300.0, default: 400.0, max: 700.0 },
        default_master: serif_reg,
        delta_masters: vec![
            Master { norm: -1.0, region: None, glyphs: build_serif_glyphs(lv, lh) },
            Master { norm: 1.0, region: None, glyphs: build_serif_glyphs(bv, bh) },
        ],
        include_ligatures: false,
    });
    fs::write(format!("{out_dir}/NeueHash-Serif[wght].ttf"), &serif_ttf).unwrap();
    println!("Built Neue Hash Serif  -> NeueHash-Serif[wght].ttf ({} B)", serif_ttf.len());

    // 4. Neue Hash Pixel [ELSH 0..100] (4-stop morph: Block -> LED Dot -> CRT Scanline -> Sparkle Star)
    let pix_0 = build_pixel_master(0.0);
    let pix_33 = build_pixel_master(33.0);
    let pix_66 = build_pixel_master(66.0);
    let pix_100 = build_pixel_master(100.0);
    render_proof_sheet(&pix_0, &upper, 13, &format!("{proof_dir}/pixel_upper.png"));
    render_proof_sheet(&pix_0, &lower, 13, &format!("{proof_dir}/pixel_lower.png"));
    let pixel_ttf = build_variable_ttf(FontSpec {
        family: "Neue Hash Pixel",
        ps_name: "NeueHash-Pixel",
        is_fixed_pitch: true,
        axis: AxisSpec { tag: "ELSH", name: "Element Shape", min: 0.0, default: 0.0, max: 100.0 },
        default_master: pix_0,
        delta_masters: vec![
            Master { norm: 0.33, region: Some((0.0, 0.66)), glyphs: pix_33 },
            Master { norm: 0.66, region: Some((0.33, 1.0)), glyphs: pix_66 },
            Master { norm: 1.0, region: Some((0.66, 1.0)), glyphs: pix_100 },
        ],
        include_ligatures: false,
    });
    fs::write(format!("{out_dir}/NeueHash-Pixel[ELSH].ttf"), &pixel_ttf).unwrap();
    println!("Built Neue Hash Pixel  -> NeueHash-Pixel[ELSH].ttf ({} B)", pixel_ttf.len());
}

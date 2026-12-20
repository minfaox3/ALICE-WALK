use super::*;

/// Optional authoring tool. The icon is already included for normal builds.
#[test]
#[ignore]
fn make_icon() {
    use tiny_skia::{FillRule, PathBuilder};
    let a = Art::new(200.);
    let mut images = Vec::new();
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut header = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for len in sizes {
        let n = len as f32;
        let mut page = Pixmap::new(len, len).unwrap();
        let circle = PathBuilder::from_circle(n * 0.5, n * 0.51, n * 0.48).unwrap();
        let mut ink = Paint::default();
        ink.set_color_rgba8(247, 204, 116, 255);
        page.fill_path(&circle, &ink, FillRule::Winding, Transform::default(), None);
        ink.set_color_rgba8(31, 75, 106, 255);
        let circle = PathBuilder::from_circle(n * 0.5, n * 0.51, n * 0.45).unwrap();
        page.fill_path(&circle, &ink, FillRule::Winding, Transform::default(), None);
        a.render(
            &mut page,
            n * 0.5,
            n * 1.62,
            Pose {
                height: n * 1.57,
                time: 0.,
                ..Pose::default()
            },
            false,
        );
        for y in 0..len {
            for x in 0..len {
                if y as f32 > n * 0.826
                    && ((x as f32 - n * 0.5).hypot(y as f32 - n * 0.51) > n * 0.48)
                {
                    page.data_mut()[((x + y * len) * 4) as usize..][..4].fill(0);
                }
            }
        }
        let bytes = page.encode_png().unwrap();
        header.extend_from_slice(&[len as u8, len as u8, 0, 0, 1, 0, 32, 0]);
        header.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        header.extend_from_slice(&at.to_le_bytes());
        at += bytes.len() as u32;
        if len == 256 {
            page.save_png(dir().join("icon.png")).unwrap();
        }
        images.extend(bytes);
    }
    header.extend(images);
    std::fs::write(dir().join("Alice.ico"), header).unwrap();
}

use super::*;

#[test]
#[ignore]
fn postcard_movie() {
    export(false)
}

/// Render a looping README demo using only the app's own artwork and motion code.
#[test]
#[ignore]
fn readme_gif() {
    export(true)
}

fn export(gif: bool) {
    let folder = dir();
    let encoder = std::env::var_os("ALICE_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let mut command = Command::new(encoder);
    // The short preview uses alternate frames and plays slightly faster.
    let fps = if gif { 20 } else { FPS };
    command.args([
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pixel_format",
        "rgba",
        "-video_size",
        &format!("{W}x{H}"),
        "-framerate",
        &fps.to_string(),
        "-i",
        "pipe:0",
        "-an",
    ]);
    if gif {
        let filter = concat!(
            "[0:v]scale=832:468:flags=lanczos,split[a][b];",
            "[a]palettegen=stats_mode=full[pal];",
            "[b][pal]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle"
        );
        command
            .args([
                "-filter_complex_threads",
                "2",
                "-filter_complex",
                filter,
                "-loop",
                "0",
            ])
            .arg(folder.join("alice-walk.gif"));
    } else {
        let codec = std::env::var_os("ALICE_H264_ENCODER").unwrap_or_else(|| "libopenh264".into());
        command
            .arg("-c:v")
            .arg(codec)
            .args([
                "-threads",
                "4",
                "-b:v",
                "4700k",
                "-g",
                "120",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(folder.join("ALICE-Walk.mp4"));
    }
    let mut child = command
        .stdin(Stdio::piped())
        .spawn()
        .expect("Install FFmpeg or set ALICE_FFMPEG to its executable");
    let mut feed = child.stdin.take().unwrap();
    let bg = backdrop();
    introduction(&Art::new(361.), &mut feed, gif);
    let art = Art::new(HEIGHT);
    let mut out = bg.clone();
    let mut proof = Pixmap::new(W, (SECONDS.div_ceil(4) as u32) * H / 4).unwrap();
    performance(|i, w, a| {
        if gif && (i >= 20 * FPS || !i.is_multiple_of(2)) {
            return;
        }
        out.data_mut().copy_from_slice(bg.data());
        for (j, (x, y, r)) in [
            (579., 353., 5.),
            (1074., 77., 4.),
            (272., 325., 4.),
            (865., 222., 6.),
            (1443., 177., 4.),
            (392., 87., 4.),
            (36., 619., 5.),
            (967., 312., 4.),
            (484., 251., 5.),
        ]
        .into_iter()
        .enumerate()
        {
            let v = (a.clock() as f32 * 2.36 + 4.17 * j as f32).sin() * 0.5 + 0.5;
            star(
                &mut out,
                x,
                y,
                r * (0.53 + v * 0.73),
                0xffefbb,
                (42. + 212. * v) as u8,
            );
        }
        art.render(&mut out, a.position().x, a.position().y, a.pose(w), true);
        if !gif
            && matches!(
                i,
                27 | 146 | 153 | 159 | 216 | 253 | 285 | 358 | 523 | 708 | 785
            )
        {
            out.save_png(folder.join(format!("take-{i}.png"))).unwrap();
        }
        if !gif && i % FPS == 14 {
            let k = i / FPS;
            let m = Transform::from_row(
                0.25,
                0.,
                0.,
                0.25,
                (k % 4) as f32 * 400.,
                (k / 4) as f32 * 225.,
            );
            proof.draw_pixmap(
                0,
                0,
                out.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                m,
                None,
            );
        }
        feed.write_all(out.data()).unwrap();
    });
    drop(feed);
    assert!(child.wait().unwrap().success());
    if !gif {
        proof.save_png(folder.join("movie-sheet.png")).unwrap();
    }
}

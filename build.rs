use resvg::{tiny_skia, usvg};
use std::path::PathBuf;

#[path = "src/core/theme/sizes/app_icon.rs"]
mod app_icon;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/fea-tec.svg");
    println!("cargo:rerun-if-changed=src/core/theme/sizes/app_icon.rs");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let tree = usvg::Tree::from_data(
        include_bytes!("assets/fea-tec.svg"),
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )?;
    let rgba = render(&tree, app_icon::APP_ICON_SIZE);
    std::fs::write(out.join("fea-tec.rgba"), &rgba)?;

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        let mut icons = ico::IconDir::new(ico::ResourceType::Icon);
        for &size in app_icon::APP_ICON_SIZES {
            let image = ico::IconImage::from_rgba_data(size, size, render(&tree, size));
            icons.add_entry(ico::IconDirEntry::encode(&image)?);
        }
        let path = out.join("fea-tec.ico");
        icons.write(std::fs::File::create(&path)?)?;
        winresource::WindowsResource::new()
            .set_icon(path.to_str().ok_or("Invalid icon path")?)
            .compile()?;
    }
    Ok(())
}

fn render(tree: &usvg::Tree, size: u32) -> Vec<u8> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("valid native icon dimensions");
    let scale = size as f32 / tree.size().width();
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(tree, transform, &mut pixmap.as_mut());
    pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect()
}

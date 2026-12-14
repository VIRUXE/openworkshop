use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    Fixes,
    TechData,
    RepairTimes,
    Wam,
    Tyres,
    TimingBelts,
    TChain,
    TGears,
    ServiceSchInd,
    ServiceIll,
    EpbBd,
    KeyPro,
    Gd,
    Fault,
    EmanCom,
    EmanPin,
    EmanTrou,
    Airbags,
    Ac,
    Abs,
    Comp,
    Wd,
    Wls,
    AppLogo,
    BtnBook,
    BtnHelp,
    BtnInfo,
    BtnOk,
    BtnRecent,
    BtnSearch,
    BtnSetup,
    BtnVehType,
    BtnWiringRef,
}

impl IconId {
    pub const ALL: &'static [IconId] = &[
        IconId::Fixes,
        IconId::TechData,
        IconId::RepairTimes,
        IconId::Wam,
        IconId::Tyres,
        IconId::TimingBelts,
        IconId::TChain,
        IconId::TGears,
        IconId::ServiceSchInd,
        IconId::ServiceIll,
        IconId::EpbBd,
        IconId::KeyPro,
        IconId::Gd,
        IconId::Fault,
        IconId::EmanCom,
        IconId::EmanPin,
        IconId::EmanTrou,
        IconId::Airbags,
        IconId::Ac,
        IconId::Abs,
        IconId::Comp,
        IconId::Wd,
        IconId::Wls,
        IconId::AppLogo,
        IconId::BtnBook,
        IconId::BtnHelp,
        IconId::BtnInfo,
        IconId::BtnOk,
        IconId::BtnRecent,
        IconId::BtnSearch,
        IconId::BtnSetup,
        IconId::BtnVehType,
        IconId::BtnWiringRef,
    ];

    pub fn bytes(self) -> &'static [u8] {
        match self {
            IconId::Fixes => include_bytes!("../assets/icons/fixes.png"),
            IconId::TechData => include_bytes!("../assets/icons/techdata.png"),
            IconId::RepairTimes => include_bytes!("../assets/icons/repairtimes.png"),
            IconId::Wam => include_bytes!("../assets/icons/wam.png"),
            IconId::Tyres => include_bytes!("../assets/icons/tyres.png"),
            IconId::TimingBelts => include_bytes!("../assets/icons/timingbelts.png"),
            IconId::TChain => include_bytes!("../assets/icons/tchain.png"),
            IconId::TGears => include_bytes!("../assets/icons/tgears.png"),
            IconId::ServiceSchInd => include_bytes!("../assets/icons/serviceschind.png"),
            IconId::ServiceIll => include_bytes!("../assets/icons/serviceill.png"),
            IconId::EpbBd => include_bytes!("../assets/icons/epb_bd.png"),
            IconId::KeyPro => include_bytes!("../assets/icons/keypro.png"),
            IconId::Gd => include_bytes!("../assets/icons/gd.png"),
            IconId::Fault => include_bytes!("../assets/icons/fault.png"),
            IconId::EmanCom => include_bytes!("../assets/icons/emancom.png"),
            IconId::EmanPin => include_bytes!("../assets/icons/emanpin.png"),
            IconId::EmanTrou => include_bytes!("../assets/icons/emantrou.png"),
            IconId::Airbags => include_bytes!("../assets/icons/airbags.png"),
            IconId::Ac => include_bytes!("../assets/icons/ac.png"),
            IconId::Abs => include_bytes!("../assets/icons/abs.png"),
            IconId::Comp => include_bytes!("../assets/icons/comp.png"),
            IconId::Wd => include_bytes!("../assets/icons/wd.png"),
            IconId::Wls => include_bytes!("../assets/icons/wls.png"),
            IconId::AppLogo => include_bytes!("../assets/icons/app_logo.png"),
            IconId::BtnBook => include_bytes!("../assets/icons/btn_book.png"),
            IconId::BtnHelp => include_bytes!("../assets/icons/btn_help.png"),
            IconId::BtnInfo => include_bytes!("../assets/icons/btn_info.png"),
            IconId::BtnOk => include_bytes!("../assets/icons/btn_ok.png"),
            IconId::BtnRecent => include_bytes!("../assets/icons/btn_recent.png"),
            IconId::BtnSearch => include_bytes!("../assets/icons/btn_search.png"),
            IconId::BtnSetup => include_bytes!("../assets/icons/btn_setup.png"),
            IconId::BtnVehType => include_bytes!("../assets/icons/btn_vehtype.png"),
            IconId::BtnWiringRef => include_bytes!("../assets/icons/btn_wiring_ref.png"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            IconId::Fixes => "fixes",
            IconId::TechData => "techdata",
            IconId::RepairTimes => "repairtimes",
            IconId::Wam => "wam",
            IconId::Tyres => "tyres",
            IconId::TimingBelts => "timingbelts",
            IconId::TChain => "tchain",
            IconId::TGears => "tgears",
            IconId::ServiceSchInd => "serviceschind",
            IconId::ServiceIll => "serviceill",
            IconId::EpbBd => "epb_bd",
            IconId::KeyPro => "keypro",
            IconId::Gd => "gd",
            IconId::Fault => "fault",
            IconId::EmanCom => "emancom",
            IconId::EmanPin => "emanpin",
            IconId::EmanTrou => "emantrou",
            IconId::Airbags => "airbags",
            IconId::Ac => "ac",
            IconId::Abs => "abs",
            IconId::Comp => "comp",
            IconId::Wd => "wd",
            IconId::Wls => "wls",
            IconId::AppLogo => "app_logo",
            IconId::BtnBook => "btn_book",
            IconId::BtnHelp => "btn_help",
            IconId::BtnInfo => "btn_info",
            IconId::BtnOk => "btn_ok",
            IconId::BtnRecent => "btn_recent",
            IconId::BtnSearch => "btn_search",
            IconId::BtnSetup => "btn_setup",
            IconId::BtnVehType => "btn_vehtype",
            IconId::BtnWiringRef => "btn_wiring_ref",
        }
    }
}

/// Holds both full-color and muted grayscale GPU textures for every embedded icon,
/// supporting live enabled/unavailable toolbar and category tile states.
pub struct IconAtlas {
    color: HashMap<IconId, TextureHandle>,
    gray: HashMap<IconId, TextureHandle>,
}

impl IconAtlas {
    pub fn load(ctx: &Context) -> Self {
        let mut color = HashMap::with_capacity(IconId::ALL.len());
        let mut gray = HashMap::with_capacity(IconId::ALL.len());

        for &id in IconId::ALL {
            if let Ok(img) = image::load_from_memory(id.bytes()) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let raw = rgba.as_raw();

                let color_img = ColorImage::from_rgba_unmultiplied(size, raw);
                let color_tex = ctx.load_texture(
                    format!("icon_{}", id.name()),
                    color_img,
                    TextureOptions::LINEAR,
                );
                color.insert(id, color_tex);

                // Desaturated + slightly lifted grayscale for unavailable toolbar icons
                let mut g_buf = Vec::with_capacity(raw.len());
                for px in raw.chunks_exact(4) {
                    let luma = (0.299 * px[0] as f32
                        + 0.587 * px[1] as f32
                        + 0.114 * px[2] as f32) as u8;
                    let lifted = ((luma as u16 * 65 + 235 * 35) / 100) as u8;
                    g_buf.extend_from_slice(&[lifted, lifted, lifted, px[3]]);
                }
                let gray_img = ColorImage::from_rgba_unmultiplied(size, &g_buf);
                let gray_tex = ctx.load_texture(
                    format!("icon_{}_gray", id.name()),
                    gray_img,
                    TextureOptions::LINEAR,
                );
                gray.insert(id, gray_tex);
            }
        }

        Self { color, gray }
    }

    pub fn get(&self, id: IconId, enabled: bool) -> Option<&TextureHandle> {
        if enabled {
            self.color.get(&id)
        } else {
            self.gray.get(&id)
        }
    }
}

pub fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(IconId::AppLogo.bytes()).ok()?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

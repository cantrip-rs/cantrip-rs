use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_of_color_get::<{ Color::Black as u8 }, 2, 0>),
    ..oracle::NOCTURNAL_RAID
};

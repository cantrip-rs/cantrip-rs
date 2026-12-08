use cantrip_api::*;
use cantrip_mechanics::{lands, statics::subtype_spell};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and "you may cast Dragon spells from the top of your
    // library" (CR 601.3).
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(subtype_spell::<{ lands::sub(Subtype::Dragon) }>, None)],
    ..oracle::KORLESSA_SCALE_SINGER
};

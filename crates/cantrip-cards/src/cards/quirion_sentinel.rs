use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::add_one_mana_of_any_color, "When this creature enters, add one mana of any color.").produces_mana(),
    ],
    ..oracle::QUIRION_SENTINEL
};

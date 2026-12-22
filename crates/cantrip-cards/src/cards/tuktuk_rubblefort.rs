use cantrip_api::*;
use cantrip_mechanics::statics::have_haste;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste."),
    ],
    ..oracle::TUKTUK_RUBBLEFORT
};

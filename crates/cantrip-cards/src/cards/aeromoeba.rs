use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::switch_this_power_and_toughness,
        "Discard a card: Switch this creature's power and toughness until end of turn.",
    )],
    ..oracle::AEROMOEBA
};

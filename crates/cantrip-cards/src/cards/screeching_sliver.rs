use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::target_player_mills::<1>, "{T}: Target player mills a card.").targets(&[targets::PLAYER])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{T}: Target player mills a card.\"",
    )],
    ..oracle::SCREECHING_SLIVER
};

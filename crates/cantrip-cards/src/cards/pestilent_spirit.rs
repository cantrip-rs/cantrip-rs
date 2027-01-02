use cantrip_api::*;
use cantrip_mechanics::statics::{INSTANT_OR_SORCERY, have_deathtouch, your_spells_of_types};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_spells_of_types::<INSTANT_OR_SORCERY>,
        have_deathtouch,
        "Instant and sorcery spells you control have deathtouch.",
    )
    .everywhere()],
    ..oracle::PESTILENT_SPIRIT
};

use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(SACRIFICE_THIS, add_n(Mana::B, 2), "Sacrifice this permanent: Add {B}{B}.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"Sacrifice this permanent: Add {B}{B}.\"",
    )],
    ..oracle::BASAL_SLIVER
};

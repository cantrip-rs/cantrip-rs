use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{1}").and(SACRIFICE_THIS), effects::each_player_discards_a_card, "{1}, Sacrifice this permanent: Each player discards a card.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{1}, Sacrifice this permanent: Each player discards a card.\"",
    )],
    ..oracle::MINDLASH_SLIVER
};

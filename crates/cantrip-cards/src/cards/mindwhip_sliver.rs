use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        effects::target_player_discards_at_random::<1>,
        "{2}, Sacrifice this permanent: Target player discards a card at random. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .timing(Timing::Sorcery)],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{2}, Sacrifice this permanent: Target player discards a card at random. Activate only as a sorcery.\"",
    )],
    ..oracle::MINDWHIP_SLIVER
};

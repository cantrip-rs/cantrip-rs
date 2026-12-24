use cantrip_api::*;
use cantrip_mechanics::{first_target_exiles_from_hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}{B}, Sacrifice this enchantment" is the cost: the enchantment is sacrificed as the ability is activated, and the
    // ability resolves without it. "Activate only as a sorcery" is the sorcery-speed restriction.
    abilities: &[ability(
        cost("{1}{B}").and(SACRIFICE_THIS),
        first_target_exiles_from_hand::<2>,
        "{1}{B}, Sacrifice this enchantment: Target opponent exiles two cards from their hand. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::OPPONENT])],
    ..oracle::VESSEL_OF_MALIGNITY
};

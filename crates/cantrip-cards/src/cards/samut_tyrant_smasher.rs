use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures you control have haste." (CR 702.10, a static ability granting a keyword in layer 6), as Fervor has it.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    abilities: &[ability(loyalty(-1), |g, item| effects::target_creature_gets_and_gains_then_scry(g, item, 2, 1, Keyword::Haste, 1), "\u{2212}1: Target creature gets +2/+1 and gains haste until end of turn. Scry 1.")
        .targets(&[targets::CREATURE])],
    ..oracle::SAMUT_TYRANT_SMASHER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be regenerated." (CR 602.2, 701.19c): the ability
/// targets a creature that is not black as it is put on the stack; the target is checked again as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP).and(discard_cards(1)),
        effects::destroy_first_target_no_regen,
        "{2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be regenerated.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::NOTORIOUS_ASSASSIN
};

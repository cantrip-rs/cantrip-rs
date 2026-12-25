use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(TAP).and(discard_cards(1)),
        effects::first_target_cant_block_this_turn,
        "{R}, {T}, Discard a card: Target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BOLA_WARRIOR
};

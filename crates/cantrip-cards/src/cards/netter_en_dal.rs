use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP).and(discard_cards(1)),
        effects::first_target_cant_attack_this_turn,
        "{W}, {T}, Discard a card: Target creature can't attack this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NETTER_EN_DAL
};

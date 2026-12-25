use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_control_a_gideon_planeswalker};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        effects::untap_targets,
        "{1}{W}: Untap target creature. Activate only if you control a Gideon planeswalker.",
    )
    .targets(&[targets::CREATURE])
    .condition(you_control_a_gideon_planeswalker)],
    ..oracle::COMPANION_OF_THE_TRIALS
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(3, untapped_creature_you_control),
        effects::tap_targets,
        "Tap three untapped creatures you control: Tap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SKAAB_WRANGLER
};

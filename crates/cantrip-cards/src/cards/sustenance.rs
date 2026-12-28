use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice a land: Target creature gets +1/+1 until end of turn." The {1} is paid as the cost, and any land you control
/// may be sacrificed (CR 701.21a); the target creature is chosen as the ability is put on the stack (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::land)),
        effects::target_creature_gets::<1, 1>,
        "{1}, Sacrifice a land: Target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SUSTENANCE
};

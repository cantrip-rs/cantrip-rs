use cantrip_api::*;
use cantrip_mechanics::{conspire, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn." (CR 611.2a). A conspire copy made by the spell may name a new creature (CR 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::BARKSHELL_BLESSING
};

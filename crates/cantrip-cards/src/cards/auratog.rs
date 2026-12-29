use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice an enchantment: This creature gets +2/+2 until end of turn." The sacrificed enchantment may be any enchantment
/// you control (CR 701.21a); the pump is on this creature (CR 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::enchantment),
        effects::this_gets::<2, 2>,
        "Sacrifice an enchantment: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::AURATOG
};

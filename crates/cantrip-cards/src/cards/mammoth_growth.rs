use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +4/+4 until end of turn." (CR 611.2a). Foretell {G} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<4, 4>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{G}")),
    ..oracle::MAMMOTH_GROWTH
};

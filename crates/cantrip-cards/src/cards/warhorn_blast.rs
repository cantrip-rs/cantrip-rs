use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+1 until end of turn." (CR 611.2a). Foretell {2}{W} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 1>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{2}{W}")),
    ..oracle::WARHORN_BLAST
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target untapped creature." (CR 701.8a, 608.2b; the target is the shared untapped-creature spec, CR 115.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UNTAPPED_CREATURE], effects::destroy_first_target),
    ..oracle::ASPHYXIATE
};

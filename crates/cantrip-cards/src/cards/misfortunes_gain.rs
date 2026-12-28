use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Its owner gains 4 life." (CR 115.1, 119.3, 701.8, 108.3): the owner is read as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_and_its_owner_gains::<4>),
    ..oracle::MISFORTUNES_GAIN
};

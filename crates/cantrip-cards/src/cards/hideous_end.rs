use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. Its controller loses 2 life." (CR 701.8, 105.2, 119.3): the controller is read as the spell
/// resolves, and the life is lost whether or not a regeneration shield or indestructibility saves the creature (CR 608.2b, 608.2h).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effects::destroy_first_target_and_its_controller_loses::<2>),
    ..oracle::HIDEOUS_END
};

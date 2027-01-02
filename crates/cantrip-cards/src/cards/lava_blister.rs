use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonbasic land unless its controller has Lava Blister deal 6 damage to them." (CR 115.1, 701.8a): as it resolves,
/// the land's controller chooses (CR 608.2d); if they take the damage it is dealt to them and the land survives, otherwise the land
/// is destroyed. A target that is gone when this resolves does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBASIC_LAND], effects::destroy_first_target_unless_its_controller_takes_damage::<6>),
    ..oracle::LAVA_BLISTER
};

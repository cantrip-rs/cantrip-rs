use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The target is chosen before the cost is paid (CR 601.2c, 601.2h): the artifact sacrificed can't be the one returned.
    spell: spell(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    // "As an additional cost to cast this spell, sacrifice an artifact." (CR 118.8)
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact)),
    ..oracle::TRASH_FOR_TREASURE
};

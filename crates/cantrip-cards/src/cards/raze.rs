use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a land. Destroy target land." (CR 118.8, 701.8a): the land sacrificed is a cost,
/// paid on casting; the target is a land chosen as the spell is cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target),
    // As an additional cost to cast this spell, sacrifice a land.
    additional_cost: Some(Cost::sacrifice(1, targets::filters::land)),
    ..oracle::RAZE
};

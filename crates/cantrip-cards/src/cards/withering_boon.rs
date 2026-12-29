use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, pay 3 life. Counter target creature spell." (CR 118.8, 601.2h, 701.6a): the life is paid as
/// the spell is cast, whatever becomes of it after that.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_SPELL], effects::counter_first_target),
    additional_cost: Some(life(3)),
    ..oracle::WITHERING_BOON
};

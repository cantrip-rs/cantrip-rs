use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Counter target instant or sorcery spell unless its controller pays {1}." (CR 701.6, 118.12a): the targeted spell's
/// controller is asked, by the original and by each copy alike. "Storm" (CR 702.40a): the shared keyword trigger.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], effects::counter_first_target_unless_pays::<1>),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::FLUSTERSTORM
};

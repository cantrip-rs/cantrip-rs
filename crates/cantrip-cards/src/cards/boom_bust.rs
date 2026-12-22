use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target land you don't control" (CR 115.1, 109.5): a land on the battlefield a player other than the spell's controller controls.
fn land_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Land) && q.controller(id) != asker.controller)
}

const LAND_YOU_DONT_CONTROL: TargetSpec = target(land_you_dont_control);

/// Boom: "Destroy target land you control and target land you don't control." (CR 608.2b, 701.8a): the targets still legal are
/// destroyed together, one of them alone if the other is not.
pub static BOOM: CardDef = CardDef {
    spell: spell(&[targets::LAND_YOU_CONTROL, LAND_YOU_DONT_CONTROL], effects::destroy_each_target),
    ..oracle::BOOM
};

/// Bust: "Destroy all lands." (CR 701.8a)
pub static BUST: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_of_type::<{ CardType::Land as u8 }>),
    ..oracle::BUST
};

pub static CARD: CardDef = CardDef {
    split: Some((&BOOM, &BUST)),
    ..oracle::BOOM_BUST
};

pub static EXTRA: &[&CardDef] = &[&BOOM, &BUST];

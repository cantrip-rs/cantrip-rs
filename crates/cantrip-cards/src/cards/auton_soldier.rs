use cantrip_api::*;
use cantrip_mechanics::{copy, myriad};
use cantrip_oracle as oracle;

/// Myriad, as the copy's exception adds it (CR 707.9a): part of its copiable values, so the tokens myriad makes have it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Auton Soldier (copy exception)",
    abilities: &[myriad::TRIGGER],
    delayed: &[myriad::EXILE],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it isn't legendary, is an artifact in addition
/// to its other types, and has myriad" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.nonlegendary().with_type(CardType::Artifact).with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::AUTON_SOLDIER };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

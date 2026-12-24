use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// The ability the copy's exception adds (CR 707.9a): "Whenever this creature attacks, it connives." Not a card anyone plays:
/// a definition for the exception's ability to be referred to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Copycrook (copy exception)",
    abilities: &[triggered(THIS_ATTACKS, effects::this_connives, "Whenever this creature attacks, it connives.")],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has [the exception's ability]."
/// A choice, not a target (CR 608.2d); the ability is part of the copy's copiable values (CR 707.9a).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    cantrip_mechanics::copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::COPYCROOK };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

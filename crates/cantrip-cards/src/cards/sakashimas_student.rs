use cantrip_api::*;
use cantrip_mechanics::{copy, ninjutsu};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's a Ninja in addition to its other creature
/// types" (CR 614.1c, 707.2, 707.9b): a choice, not a target (CR 608.2d). Put onto the battlefield with ninjutsu it is attacking all the
/// same, and the creature returned to pay for that is no longer there to copy (the rulings).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| copy.with_subtype(q.words(entering).subtype(Subtype::Ninja)))
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    abilities: &[
        ninjutsu::ninjutsu(mana("{1}{U}"), "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)"),
    ],
    ..oracle::SAKASHIMAS_STUDENT
};

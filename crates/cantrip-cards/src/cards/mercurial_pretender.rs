use cantrip_api::*;
use cantrip_mechanics::{copy, effects};
use cantrip_oracle as oracle;

/// The ability the copy's exception adds (CR 707.9a).
pub static EXCEPTION: CardDef = CardDef {
    name: "Mercurial Pretender (copy exception)",
    abilities: &[ability(cost("{2}{U}{U}"), effects::return_this_to_hand, "{2}{U}{U}: Return this creature to its owner's hand.")],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of a creature you control, except it has [the exception's ability]" (CR 614.1c, 707.2,
/// 707.9a): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy_of_creature_you_control(g, entry, |q, copy| copy.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 }))
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MERCURIAL_PRETENDER };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

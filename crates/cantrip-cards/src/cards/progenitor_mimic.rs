use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// The ability the copy's exception adds (CR 707.9a). The token is a copy of this creature, so it has the ability too, and never uses it: the
/// intervening "if" is asked as it would trigger and again as it resolves (CR 603.4).
pub static EXCEPTION: CardDef = CardDef {
    name: "Progenitor Mimic (copy exception)",
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| copy::create_token_copy_of_it(g, item, |_, copy| copy), "At the beginning of your upkeep, if this creature isn't a token, create a token that's a copy of this creature.")
            .condition(copy::not_a_token),
    ],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has [the exception's ability]" (CR 614.1c,
/// 707.2, 707.9a): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| copy.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 }))
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::PROGENITOR_MIMIC };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

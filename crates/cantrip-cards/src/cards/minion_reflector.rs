use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "It has haste and is sacrificed at the end step", "Pay {cost}", "Don't pay");

/// The ability the token has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for it to be referred to by. A
/// copy of the token has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Minion Reflector (copy exception)",
    abilities: &[triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this permanent.")],
    ..CardDef::BLANK
};

/// "You may pay {2}. If you do, create a token that's a copy of that creature, except it has haste and [the exception's ability]" (CR
/// 118.12, 608.2h, 707.9a): a creature that has left is copied as it last was.
fn pay_for_a_reflection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{2}"), &PAY)? {
        return Ok(());
    }
    let exception = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    let values = g.copiable_values(creature).with_keyword(Keyword::Haste).with_ability(exception);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
        pay_for_a_reflection,
        "Whenever a nontoken creature you control enters, you may pay {2}. If you do, create a token that's a copy of that creature, except it has haste and \"At the beginning of the end step, sacrifice this permanent.\"",
    )],
    ..oracle::MINION_REFLECTOR
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

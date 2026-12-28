use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const PAY_TO_COPY_CREATURE: Question = Question::new(
    "PayToCopyCreature",
    "pay {cost} to create a token that's a copy of {subject}?",
    "The token is a copy of that creature as it last existed",
    "Pay",
    "Don't pay",
);

/// "You may pay {G}{U}. If you do, create a token that's a copy of that creature." The creature is the event's subject (the
/// nontoken creature that entered), and the copy is of its copiable values as they last existed (CR 707.2, 608.2h). The payment is
/// asked as the ability resolves (CR 608.2d), and the copy is a token under Riku's controller's control (CR 111.1).
fn may_pay_then_copy_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{G}{U}"), &PAY_TO_COPY_CREATURE)? {
        return Ok(());
    }
    let values = g.copiable_values(creature);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "Whenever you cast an instant or sorcery spell, you may pay {U}{R}. If you do, copy that spell. You may choose new targets for the
/// copy" (CR 707.10, 707.10c, 118.12): the trigger is asked as the spell is cast, and the payment as it resolves (CR 608.2d). A spell
/// another player casts does not count. The second ability is "Whenever another nontoken creature you control enters" (CR 603.6a),
/// about the creature that entered.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            |g, item| copy::may_pay_then_copy_the_cast_spell(g, item, cost("{U}{R}")),
            "Whenever you cast an instant or sorcery spell, you may pay {U}{R}. If you do, copy that spell. You may choose new targets for the copy.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>),
            may_pay_then_copy_that_creature,
            "Whenever another nontoken creature you control enters, you may pay {G}{U}. If you do, create a token that's a copy of that creature.",
        ),
    ],
    ..oracle::RIKU_OF_TWO_REFLECTIONS
};

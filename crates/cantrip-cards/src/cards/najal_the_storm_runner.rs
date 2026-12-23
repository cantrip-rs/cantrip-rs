use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{copy, delayed};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {2} to copy the next instant or sorcery spell you cast this turn?", "", "Pay {cost}", "Don't pay");

/// "You may cast sorcery spells as though they had flash" (CR 601.3b, 702.8a): its controller's, from whatever zone they cast
/// them from, the spell judged as the face that would be cast (CR 601.3e).
fn sorcery_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).is(CardType::Sorcery)
}

/// "You may pay {2}. If you do, when you next cast an instant or sorcery spell this turn, copy it" (CR 118.12, 603.7b): the payment
/// is made as this resolves, and the delayed ability, number 0 of the card's `delayed` list, is set up at once.
fn may_pay_then_watch_for_the_next_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        delayed::next_this_turn(g, item, 0, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        may_pay_then_watch_for_the_next_spell,
        "Whenever Najal attacks, you may pay {2}. If you do, when you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy.",
    )],
    delayed: &[copy::COPY_IT_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST],
    flash_rules: &[sorcery_you_cast],
    ..oracle::NAJAL_THE_STORM_RUNNER
};

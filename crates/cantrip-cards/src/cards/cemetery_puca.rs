use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dies" (CR 700.4, 603.10a): any creature, this one too, read as it last was on the battlefield. The trigger is
/// about that creature.
fn a_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let died = triggers::dying(q, source, triggers::Which::A, event, |q, old| q.chars(old).is(CardType::Creature))?;
    Fired::about(Target::Object(died))
}

const PAY: Question = Question::new("BecomeCopy", "pay {cost}?", "This creature becomes a copy of the creature that died and keeps this ability", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, this creature becomes a copy of that creature, except it has this ability" (CR 118.12, 707.2,
/// 707.9a): the creature as it last was on the battlefield (CR 608.2h), so one that was a copy is copied as that copy.
fn may_pay_to_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        copy::this_becomes_a_copy_of(g, item, died, |copied| copied.with_ability(item.ability), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_creature_dies),
        may_pay_to_become_a_copy,
        "Whenever a creature dies, you may pay {1}. If you do, this creature becomes a copy of that creature, except it has this ability.",
    )],
    ..oracle::CEMETERY_PUCA
};

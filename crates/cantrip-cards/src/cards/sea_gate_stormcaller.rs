use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, copy the next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it. If
/// this creature was kicked, copy that spell twice instead" (CR 603.7b, 702.33d): the delayed ability is set up as the creature enters,
/// carrying how many copies it makes, two if the kicker was paid as the creature was cast (`Obj::kicked`, read as the trigger resolves).
fn copy_the_next_mana_value_two_or_less_once_or_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies = if g.obj(item.object).kicked > 0 { 2 } else { 1 };
    delayed::watch_for_the_next_carrying(g, item, 0, copies);
    Ok(())
}

/// "When you next cast an instant or sorcery spell with mana value 2 or less this turn, copy that spell. You may choose new targets for
/// the copy" (CR 202.3, 603.7b, 707.10c): the delayed ability number 0, which ends with the turn if no such spell is cast.
const COPY_THE_NEXT: AbilityDef = triggered(
    when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_with_mana_value_at_most::<2>),
    copy::copy_the_cast_spell_times_carried,
    "copy the next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it.",
);

pub static CARD: CardDef = CardDef {
    // "Kicker {4}{U}" (CR 702.33a): paying it kicks the creature once, which copies the spell twice instead of once.
    kicker: kicker(mana("{4}{U}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        copy_the_next_mana_value_two_or_less_once_or_twice,
        "When this creature enters, copy the next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it. If this creature was kicked, copy that spell twice instead. You may choose new targets for the copies.",
    )],
    delayed: &[COPY_THE_NEXT],
    ..oracle::SEA_GATE_STORMCALLER
};

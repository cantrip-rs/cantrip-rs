use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "it gets +1/+0 until end of turn for each creature card put into your graveyard this way" (CR 611.2a): the attacking creature
/// gets the number of creature cards the mill carried (`StackItem::chosen`), as the delayed ability resolves.
fn pump_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    let Some(creatures) = item.chosen.and_then(ChosenValue::number) else { return Ok(()) };
    pump(g, item.object, attacker, creatures as i32, 0);
    Ok(())
}

/// "Mill four cards" (CR 701.17a). The creature cards that were put into your graveyard this way are counted, not one a replacement
/// effect sent to another zone; the delayed ability watches for attackers this turn (CR 603.7b), carrying the number, 0 included.
fn mill_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 4);
    let creatures = milled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard) && g.chars(card).is(CardType::Creature)).count();
    g.delayed_trigger_carrying(
        DelayedWhen::ThisTurn,
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
        ChosenValue::Number(count_u32(creatures)),
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_four),
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::a_creature_attacks),
        pump_attacker,
        "Whenever a creature attacks this turn, it gets +1/+0 until end of turn for each creature card put into your graveyard this way.",
    )],
    ..oracle::SONG_OF_BLOOD
};

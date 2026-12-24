use cantrip_api::*;
use cantrip_mechanics::{convert, living_metal::LIVING_METAL, more_than_meets_the_eye, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

fn counter_and_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    convert::convert_self(g, item)
}

/// "Put all exiled cards you own with intel counters on them into your hand" (CR 406.3, 108.3): whichever Flamewar put the counters there.
fn take_the_intel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> =
        g.state().zone(Zone::exile(item.controller)).iter().copied().filter(|&card| g.obj(card).counters(CounterKind::Intel) > 0).collect();
    g.return_to_hand(&cards);
    Ok(())
}

/// "Exile that many cards from the top of your library face down. Put an intel counter on each of them. Convert Flamewar" (CR 406.3,
/// 122.1): nobody may look at them.
fn exile_intel_and_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, item.matched_damage_amount() as usize);
    let exiled = g.exile_face_down(&cards, None);
    let counters: Vec<_> = exiled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).map(|card| (card, CounterKind::Intel, 1)).collect();
    g.add_counters_together(&counters);
    convert::convert_self(g, item)
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_intel_and_convert,
        "Whenever Flamewar deals combat damage to a player, exile that many cards from the top of your library face down. Put an intel counter on each of them. Convert Flamewar.",
    )
    .damage_amount()],
    ..oracle::FLAMEWAR_STREETWISE_OPERATIVE
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{B}{R}"), "More Than Meets the Eye {B}{R} (You may cast this card converted for {B}{R}.)")],
    abilities: &[
        ability(
            sacrifice(1, targets::filters::another_artifact),
            counter_and_convert,
            "Sacrifice another artifact: Put a +1/+1 counter on Flamewar and convert it. Activate only as a sorcery.",
        )
        .sorcery_speed(),
        ability(
            cost("{1}").and(DISCARD_HAND),
            take_the_intel,
            "{1}, Discard your hand: Put all exiled cards you own with intel counters on them into your hand.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::FLAMEWAR_BRASH_VETERAN
};

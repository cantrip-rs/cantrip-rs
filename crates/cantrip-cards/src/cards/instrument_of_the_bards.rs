use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value equal to the number of harmony counters on Instrument of the Bards,
/// reveal it, and put it into your hand. If that card is legendary, create a Treasure token. Then shuffle" (CR 701.23, 202.3,
/// 111.10a): the Treasure is made before the shuffle (CR 608.2c), and none is where no card was found.
fn play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let harmonies = g.obj(item.object).counters(CounterKind::Harmony) as u32;
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_exactly(harmonies));
    let found = library::search(g, me, me, item.object, SearchDestination::Hand, rule)?;
    g.reveal(me, &found);
    let legendary = found.iter().any(|&card| g.chars(card).supertypes.legendary);
    library::put_found_into_hand(g, me, &found, true);
    if legendary {
        tokens::create_treasure(g, me)?;
    }
    g.shuffle(me);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Harmony as usize }>,
            "At the beginning of your upkeep, you may put a harmony counter on Instrument of the Bards.",
        ),
        ability(
            cost("{3}{G}").and(TAP),
            play,
            "{3}{G}, {T}: Search your library for a creature card with mana value equal to the number of harmony counters on Instrument of the Bards, reveal it, and put it into your hand. If that card is legendary, create a Treasure token. Then shuffle.",
        ),
    ],
    ..oracle::INSTRUMENT_OF_THE_BARDS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

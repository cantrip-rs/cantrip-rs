use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_from_nothing};
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "Put two eon counters on this enchantment, then mill cards equal to the number of eon counters on it" (CR 608.2c, 701.17): counted
/// once the two are on it, as it last was if it has left the battlefield (CR 608.2h).
fn two_eon_counters_then_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Eon, 2);
    let eons = g.state().obj(item.object).counters(CounterKind::Eon);
    g.mill(item.controller, eons.max(0) as u32);
    Ok(())
}

/// "Return a creature card from your graveyard to the battlefield": chosen as the draw is replaced, not targeted. Whether one was
/// returned: with no creature card, or with one that can't enter the battlefield, none was.
fn return_a_creature(g: &mut dyn Game, asker: &Asker) -> Result<bool, Suspend> {
    let you = asker.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = choose::select(g, you, asker.source, Purpose::PutOntoBattlefield, graveyard, select::creature_cards(select::as_many_as_can(1)))?;
    let Some(&card) = chosen.first() else { return Ok(false) };
    Ok(g.put_onto_battlefield(card, you, false)? != card)
}

/// "Instead return a creature card from your graveyard to the battlefield. If you can't, you lose the game" (CR 614.1a, 104.3e): done
/// for each draw replaced, one at a time (CR 121.2).
fn return_a_creature_or_lose(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    if let Ok(false) = return_a_creature(g, asker) {
        g.lose_game(asker.controller);
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_from_nothing,
        instead_of_drawing,
        "returns a creature card from your graveyard to the battlefield instead, or you lose the game",
    )
    .then(return_a_creature_or_lose)],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        two_eon_counters_then_mill,
        "At the beginning of your upkeep, put two eon counters on this enchantment, then mill cards equal to the number of eon counters on it.",
    )],
    ..oracle::OUT_OF_THE_TOMBS
};

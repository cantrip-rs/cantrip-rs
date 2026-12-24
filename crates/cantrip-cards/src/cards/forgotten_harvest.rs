use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may exile a land card from your graveyard. If you do, put a +1/+1 counter on target
/// creature." Choosing no land is declining (CR 608.2d); with no land card in the graveyard nothing is asked. The target was
/// chosen as the trigger went on the stack, and is read again as the ability resolves: a creature that has left gets nothing.
fn exile_land_for_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, graveyard, select::LAND_CARD)?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.exile_all(&chosen);
    g.end_sentence();
    effects::plus_one_counter_on_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, exile_land_for_a_counter, "At the beginning of your upkeep, you may exile a land card from your graveyard. If you do, put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::FORGOTTEN_HARVEST
};

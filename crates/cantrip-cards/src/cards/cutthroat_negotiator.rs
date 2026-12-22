use cantrip_api::*;
use cantrip_mechanics::{effects, parley, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you create a tapped Treasure
/// token. Then each player draws a card."
fn parley_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, nonland, true)?;
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        parley_treasures,
        "Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a tapped Treasure token. Then each player draws a card.",
    )],
    ..oracle::CUTTHROAT_NEGOTIATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

use cantrip_api::*;
use cantrip_mechanics::{effects, parley, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you create a Map token. Then each
/// player draws a card."
fn parley_maps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    tokens::create_by_rule(g, item.controller, &tokens::MAP, nonland, false)?;
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        parley_maps,
        "Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a Map token. Then each player draws a card.",
    )],
    ..oracle::STORM_FLEET_NEGOTIATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::MAP];

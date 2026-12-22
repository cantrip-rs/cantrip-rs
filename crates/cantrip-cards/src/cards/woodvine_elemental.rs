use cantrip_api::*;
use cantrip_mechanics::{effects, parley, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, attacking creatures you control
/// get +1/+1 until end of turn. Then each player draws a card." The creatures are those attacking as the ability resolves
/// (CR 611.2c).
fn parley_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g) as i32;
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |q, id| q.is_attacking(id) && q.controller(id) == you, nonland, nonland);
    g.end_sentence();
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        parley_pump,
        "Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, attacking creatures you control get +1/+1 until end of turn. Then each player draws a card.",
    )],
    ..oracle::WOODVINE_ELEMENTAL
};

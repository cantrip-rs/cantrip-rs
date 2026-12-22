use cantrip_api::*;
use cantrip_mechanics::{effects, parley};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, add {G} and you gain 1 life.
/// Then each player draws a card." Not a mana ability, since it moves cards from libraries (CR 605.1a and the ruling): it uses
/// the stack.
fn parley_mana_and_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    g.add_mana(item.controller, Mana::G, nonland);
    g.gain_life(item.controller, nonland as i32);
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        parley_mana_and_life,
        "Parley — {T}: Each player reveals the top card of their library. For each nonland card revealed this way, add {G} and you gain 1 life. Then each player draws a card.",
    )],
    ..oracle::SELVALA_EXPLORER_RETURNED
};

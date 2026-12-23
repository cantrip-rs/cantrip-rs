use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "When this creature enters, draw a card if a creature died this turn. Otherwise, each player sacrifices a creature of their
/// choice" (CR 608.2c, 701.21a): the "if" is checked as the ability resolves, so any creature that died earlier this turn
/// counts. The Gravelighter is on the battlefield for the sacrifice, so it may be the creature its controller gives up.
fn draw_if_a_creature_died_this_turn_otherwise_each_player_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_died_this_turn(g, None) > 0 {
        effects::draw(g, item, 1)
    } else {
        effects::each_player_sacrifices_creatures::<1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_if_a_creature_died_this_turn_otherwise_each_player_sacrifices,
        "When this creature enters, draw a card if a creature died this turn. Otherwise, each player sacrifices a creature of their choice.",
    )],
    ..oracle::GRAVELIGHTER
};

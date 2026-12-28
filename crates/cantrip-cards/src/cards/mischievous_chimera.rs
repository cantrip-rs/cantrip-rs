use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to each opponent. Scry 1." (CR 603.2).
fn ping_each_opponent_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 1);
    g.end_sentence();
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        ping_each_opponent_then_scry,
        "Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to each opponent. Scry 1.",
    )],
    ..oracle::MISCHIEVOUS_CHIMERA
};

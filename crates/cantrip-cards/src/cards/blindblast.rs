use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Blindblast deals 1 damage to target creature. That creature can't block this turn." (CR 120.3, 509.1a), then "Draw a card."
/// (CR 121.1). Nothing happens, and nothing is drawn, when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target_and_a_creature_cant_block_this_turn::<1>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BLINDBLAST };

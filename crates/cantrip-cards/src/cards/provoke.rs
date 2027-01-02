use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap target creature you don't control. That creature blocks this turn if able." (CR 701.26b, 509.1c), then "Draw a card." (CR 121.1).
/// Nothing happens, and nothing is drawn, when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.untap(creature);
    }
    g.end_sentence();
    effects::target_creature_blocks_this_turn_if_able(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect), ..oracle::PROVOKE };

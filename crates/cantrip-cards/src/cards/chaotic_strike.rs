use cantrip_api::*;
use cantrip_mechanics::{combat, effects, pump, targets};
use cantrip_oracle as oracle;

/// "Flip a coin. If you win the flip, target creature gets +1/+1 until end of turn. Draw a card." A spell whose only target has
/// become illegal does nothing: no flip, no draw (CR 608.2b). Once it resolves, the draw is not conditional on the flip, and
/// the flip is a coin flip (CR 705.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won && let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, 1, 1);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    cast_only_if: Some(combat::cast_only_after_blockers),
    ..oracle::CHAOTIC_STRIKE
};

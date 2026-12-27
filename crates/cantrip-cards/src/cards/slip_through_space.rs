use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature can't be blocked this turn. Draw a card." (CR 509.1b, 611.2a, 608.2c): with the target illegal as it resolves the
/// spell does nothing, the draw included (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::SLIP_THROUGH_SPACE
};

use cantrip_api::*;
use cantrip_mechanics::{library, pump, targets};
use cantrip_oracle as oracle;

/// "Choose target creature. Reveal cards from the top of your library until you reveal a nonland card. That creature gets +X/-X
/// until end of turn, where X is that card's mana value. Put all cards revealed this way on the bottom of your library in any
/// order." With the target illegal nothing is revealed (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    library::reveal_until_nonland_for_its_mana_value_then_bottom(g, item, |g, x| {
        pump(g, item.object, creature, x, -x);
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ERRATIC_MUTATION
};

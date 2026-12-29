use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. If you control a blue creature, draw a card, then discard a card." (CR 701.6a, 121.1, 701.9): the creature is
/// looked for only as this resolves, and with one the draw and the discard are mandatory (the ruling), also when the spell can't be
/// countered. With its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    let blue = effects::creatures_on_the_battlefield_of_color(g, item.object, Color::Blue);
    if blue.into_iter().any(|id| g.controller(id) == item.controller) {
        effects::loot(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::STATUTE_OF_DENIAL };

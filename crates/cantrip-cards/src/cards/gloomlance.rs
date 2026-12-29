use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If that creature was green or white, its controller discards a card." (CR 701.8a, 608.2h): the
/// creature's controller and colors are read before it is destroyed, as it was on the battlefield (the last known information);
/// once destroyed it is a new object, so nothing about it is read after. Its controller chooses the card (CR 701.9a); with an
/// empty hand nothing is discarded.
fn destroy_it_then_discard_if_green_or_white(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else {
        return Ok(());
    };
    let controller = g.controller(creature);
    let colors = g.chars(creature).colors;
    g.destroy(creature);
    if colors.has(g.words(item.object).color(Color::Green)) || colors.has(g.words(item.object).color(Color::White)) {
        discard_chosen(g, controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_it_then_discard_if_green_or_white),
    ..oracle::GLOOMLANCE
};

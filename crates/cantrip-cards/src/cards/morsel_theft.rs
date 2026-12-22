use cantrip_api::*;
use cantrip_mechanics::{effects, prowl, targets};
use cantrip_oracle as oracle;

/// "Target player loses 3 life and you gain 3 life. If this spell's prowl cost was paid, draw a card." (CR 119.3, 702.76a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life_you_gain_life(g, item, 3)?;
    g.end_sentence();
    if prowl::paid(g, item.object) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{1}{B}"), "Prowl {1}{B}")],
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::MORSEL_THEFT
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn." then "Draw a card."
/// (CR 611.2a, 121.1): the protection first, then the draw; a spell whose only target is gone does nothing at all.
fn protection_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_you_control_gains_protection_from_chosen_color(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], protection_and_draw),
    ..oracle::SHELTER
};

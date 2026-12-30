use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker. If its mana value was 3 or less, you gain 3 life" (CR 701.8, 608.2h): the mana value
/// is read as the target was before it is destroyed, and the life is gained whether or not it was destroyed (indestructible). With its
/// one target illegal the spell does nothing at all (CR 608.2b).
fn destroy_and_gain_three_if_cheap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let cheap = g.mana_value(target) <= 3;
    destroy_target(g, item, 0);
    g.end_sentence();
    if cheap {
        g.gain_life(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_and_gain_three_if_cheap),
    ..oracle::EXTINGUISH_THE_LIGHT
};

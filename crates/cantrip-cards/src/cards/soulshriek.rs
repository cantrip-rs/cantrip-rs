use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard. Sacrifice
/// that creature at the beginning of the next end step." The sacrifice is a delayed trigger about that creature (CR 603.7a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gets_x_power_for_creature_cards_in_your_graveyard(g, item)?;
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice that creature at the beginning of the next end step.")],
    ..oracle::SOULSHRIEK
};

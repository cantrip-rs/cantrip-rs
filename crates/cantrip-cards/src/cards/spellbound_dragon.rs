use cantrip_api::*;
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, draw a card, then discard a card. This creature gets +X/+0 until end of turn, where X is the
/// discarded card's mana value" (CR 121.1, 701.9, 611.2a): the value is the card as it last existed in the graveyard it went to,
/// so {X} counts as 0 (CR 202.3e); if nothing was discarded there is no pump.
fn draw_then_discard_and_pump_by_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = effects::loot_discarding(g, item.controller, item.object)?;
    if let Some(&card) = discarded.first() {
        if hand::discarded_chars(&*g, card).is_some() {
            let x = g.mana_value(card) as i32;
            cantrip_mechanics::pump(g, item.object, item.object, x, 0);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        draw_then_discard_and_pump_by_its_mana_value,
        "Whenever this creature attacks, draw a card, then discard a card. This creature gets +X/+0 until end of turn, where X is the discarded card's mana value.",
    )],
    ..oracle::SPELLBOUND_DRAGON
};

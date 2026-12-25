use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

/// "That player draws an additional card for each growth counter on this enchantment, then this enchantment deals damage to the player
/// equal to the number of cards they drew this way" (CR 121.2, 120.1): the cards really drawn, not those a replacement effect took.
fn draws_and_is_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let growth = g.obj(item.object).counters(CounterKind::Growth).max(0) as u32;
    let drawn = g.draw_with_receipt(player, growth).len() as u32;
    g.damage(item.object, Target::Player(player), drawn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::counters_on_self::<{ CounterKind::Growth as usize }, 1>,
            "At the beginning of your upkeep, put a growth counter on this enchantment.",
        ),
        triggered(triggers::EACH_OPPONENTS_DRAW_STEP, draws_and_is_dealt_damage, "At the beginning of each opponent's draw step, that player draws an additional card for each growth counter on this enchantment, then this enchantment deals damage to the player equal to the number of cards they drew this way."),
    ],
    ..oracle::MALIGNANT_GROWTH
};

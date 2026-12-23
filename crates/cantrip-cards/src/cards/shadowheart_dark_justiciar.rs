use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Draw X cards, where X is that creature's power": the power the creature sacrificed for this activation had as it last existed on
/// the battlefield (CR 608.2h); zero or less draws nothing (CR 107.1b).
fn draw_cards_equal_to_the_sacrificed_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().map_or(0, |&creature| targets::power_or_last_known(g, creature));
    g.draw(item.controller, power.max(0) as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}, {T}").and(sacrifice(1, targets::filters::another_creature)),
        draw_cards_equal_to_the_sacrificed_power,
        "{1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power.",
    )],
    ..oracle::SHADOWHEART_DARK_JUSTICIAR
};

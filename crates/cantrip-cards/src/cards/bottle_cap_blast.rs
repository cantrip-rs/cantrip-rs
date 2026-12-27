use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Bottle-Cap Blast deals 5 damage to any target. If excess damage was dealt to a permanent this way, create that many tapped
/// Treasure tokens." Excess damage (CR 120.10) is judged by the damage procedure after any replacement or prevention: beyond
/// lethal damage for a creature, beyond its loyalty for a planeswalker, on whichever permanents a redirection
/// left it (CR 614.9). A player is no permanent and has no excess damage.
fn five_damage_and_treasures_for_the_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let excess = g.damage_result(item.object, item.target(0), 5).excess();
    if excess > 0 {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, excess, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], five_damage_and_treasures_for_the_excess),
    ..oracle::BOTTLE_CAP_BLAST
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

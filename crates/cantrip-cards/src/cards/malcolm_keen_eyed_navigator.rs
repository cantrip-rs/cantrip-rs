use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You create a Treasure token for each opponent dealt damage" (CR 111.10a).
fn a_treasure_for_each_opponent_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damaged = triggers::opponents_your_pirates_damaged(g, item).len() as u32;
    tokens::create_by_rule(g, item.controller, &TREASURE, damaged, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::pirates_you_control_deal_damage_to_opponents),
        a_treasure_for_each_opponent_dealt_damage,
        "Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )
    .sums_per_subject()],
    ..oracle::MALCOLM_KEEN_EYED_NAVIGATOR
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];

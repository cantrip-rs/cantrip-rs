use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

const PIRATE: u16 = lands::sub(Subtype::Pirate);

/// "You create a Treasure token for each opponent dealt damage" (CR 111.10a): each opponent once, however many of the Pirates hit that
/// player, and only the damage that triggered this, not what has been dealt since.
fn a_treasure_for_each_opponent_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damaged = triggers::opponents_dealt_that_damage::<PIRATE>(g, item);
    tokens::create_by_rule(g, item.controller, &TREASURE, damaged.len() as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_damage_to_opponents::<PIRATE>),
        a_treasure_for_each_opponent_dealt_damage,
        "Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )
    .sums_per_subject()],
    ..oracle::MALCOLM_KEEN_EYED_NAVIGATOR
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];

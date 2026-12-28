use cantrip_api::*;
use cantrip_mechanics::library::exile_top_may_play;
use cantrip_mechanics::{targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "Exile cards equal to its power from the top of its owner's library. You may cast spells from among those cards for as long
/// as they remain exiled, and mana of any type can be spent to cast them." (CR 608.2h, 601.3, 609.4b): the power the creature
/// last had, none for 0 or less (CR 107.1b); "its owner" is the owner of that card. Cast, so a land is never played; each
/// spell at its own timing, for its own cost.
fn exile_its_power_in_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let power = g.chars(creature).power.unwrap_or(0).max(0) as usize;
    let owner = g.obj(creature).owner;
    exile_top_may_play(g, owner, power, item.controller, PlayGrant { any_type: true, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_AN_OPPONENT_CONTROLS),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        exile_its_power_in_cards,
        "When enchanted creature dies, exile cards equal to its power from the top of its owner's library. You may cast spells from among those cards for as long as they remain exiled, and mana of any type can be spent to cast them.",
    )],
    ..oracle::DEAD_MANS_CHEST
};

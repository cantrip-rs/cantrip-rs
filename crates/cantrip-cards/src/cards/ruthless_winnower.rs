use cantrip_api::*;
use cantrip_mechanics::{lands, sacrifice_one_of, targets, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "That player sacrifices a non-Elf creature of their choice" (CR 701.21a): the player whose upkeep it is, the Winnower's
/// controller included; with no non-Elf creature nothing happens. The type is read through the words of its text (CR 612.2).
fn that_player_sacrifices_a_non_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let asker = g.item_asker(item, item.controller);
    let mut eligible = g.permanents_of(player);
    eligible.retain(|&id| targets::creature_not_of_subtype::<{ lands::sub(Subtype::Elf) }>(&*g, &asker, Target::Object(id)));
    sacrifice_one_of(g, player, item.object, 1, eligible)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_PLAYERS_UPKEEP,
        that_player_sacrifices_a_non_elf,
        "At the beginning of each player's upkeep, that player sacrifices a non-Elf creature of their choice.",
    )],
    ..oracle::RUTHLESS_WINNOWER
};

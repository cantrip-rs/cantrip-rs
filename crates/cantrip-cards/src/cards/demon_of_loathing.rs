use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "That player sacrifices a creature of their choice" (CR 701.21a): the player this creature dealt combat damage to (the trigger's
/// subject). The player chooses among their creatures, and is not asked when they control only one; no creature, nothing happens.
fn damaged_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        damaged_player_sacrifices_a_creature,
        "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.",
    )],
    ..oracle::DEMON_OF_LOATHING
};

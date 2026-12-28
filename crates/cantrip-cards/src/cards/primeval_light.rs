use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy all enchantments target player controls" (CR 701.8a, 115.1): every enchantment the targeted player controls, destroyed at
/// once. An enchantment that player does not control is spared.
fn destroy_all_enchantments_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let doomed: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Enchantment)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], destroy_all_enchantments_target_player_controls),
    ..oracle::PRIMEVAL_LIGHT
};

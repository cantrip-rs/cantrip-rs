use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers};
use cantrip_oracle as oracle;

/// "You may put a Goblin permanent card from your hand onto the battlefield." (CR 608.2d, 110.4a): a kindred artifact or
/// enchantment with the type will do (the ruling). "Goblin" is read through this card's words (CR 612.2).
fn put_a_goblin_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    hand::may_put_onto_battlefield(g, item.controller, item.object, |chars| targets::is_permanent_card(chars) && chars.has_subtype(goblin))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        put_a_goblin_from_hand,
        "Whenever this creature deals damage to a player, you may put a Goblin permanent card from your hand onto the battlefield.",
    )],
    ..oracle::GOBLIN_LACKEY
};

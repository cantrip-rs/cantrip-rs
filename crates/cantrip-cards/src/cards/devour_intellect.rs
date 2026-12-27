use cantrip_api::*;
use cantrip_mechanics::{effects, hand, spent, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards a card. If mana from a Treasure was spent to cast this spell, instead that player reveals their hand,
/// you choose a nonland card from it, then that player discards that card" (CR 608.2c: one or the
/// other). A copy of the spell had no mana spent on it (CR 707.10), so its target chooses the card.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if spent::mana_from_a_treasure_spent_to_cast(g, item.object) {
        hand::discard_chosen_nonland_from_revealed_hand(g, item, player)?;
        return Ok(());
    }
    effects::target_player_discards::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::DEVOUR_INTELLECT
};

use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of each opponent's upkeep, this enchantment deals damage to that player equal to the number of cards in that
/// player's hand" (CR 503.1a, 120.3): the damage is dealt by this enchantment, to the opponent the upkeep began for, counting the
/// hand as it is when the trigger resolves (CR 608.2h). An empty hand deals none.
fn damage_equal_to_cards_in_that_players_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let cards = g.hand_of(player).len() as u32;
    g.damage(item.object, Target::Player(player), cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Players have no maximum hand size" (CR 402.2): every player, the same rule Folio of Fancies prints for its controller alone.
    play_rules: &[PlayRule::MaximumHandSizeOf(|_, _, _| true, |_, _| None)],
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        damage_equal_to_cards_in_that_players_hand,
        "At the beginning of each opponent's upkeep, this enchantment deals damage to that player equal to the number of cards in that player's hand.",
    )],
    ..oracle::PRICE_OF_KNOWLEDGE
};

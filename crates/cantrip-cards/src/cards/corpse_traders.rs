use cantrip_api::*;
use cantrip_mechanics::{hand, targets, targets::filters};
use cantrip_oracle as oracle;

/// "{2}{B}, Sacrifice a creature: Target opponent reveals their hand. You choose a card from it. That player discards that card.
/// Activate only as a sorcery." (CR 701.9a, 118.3, 608.2b): any card may be taken, the sacrificed creature may be the Traders itself.
fn reveal_hand_you_choose_a_card_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand(g, item, opponent, Purpose::TakeFromHand, |_, _| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(sacrifice(1, filters::creature)),
        reveal_hand_you_choose_a_card_discards,
        "{2}{B}, Sacrifice a creature: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::CORPSE_TRADERS
};

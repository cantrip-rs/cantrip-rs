use cantrip_api::*;
use cantrip_mechanics::{hand, select, targets};
use cantrip_oracle as oracle;

/// "Look at target player's hand and choose a card from it. That player discards that card." (CR 608.2d, 701.9a, 701.20e): only the
/// Surgeon's controller looks at the hand; it is not revealed.
fn look_at_hand_you_choose_a_card_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::look_at_hand_and_discard_chosen(g, item, player, select::CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(SACRIFICE_THIS),
        look_at_hand_you_choose_a_card_discards,
        "{1}{B}, Sacrifice this creature: Look at target player's hand and choose a card from it. That player discards that card. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::THRULL_SURGEON
};

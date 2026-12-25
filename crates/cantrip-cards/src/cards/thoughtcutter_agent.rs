use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player loses 1 life and reveals their hand." The life is lost first, then the hand is revealed (CR 608.2c); a target
/// that is no longer legal does neither (CR 608.2b), and the reveal is of the hand as it is then, empty or not.
fn target_player_loses_1_and_reveals_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<1>(g, item)?;
    if let Some(player) = targets::player(g, item, 0) {
        let hand = g.hand_of(player).to_vec();
        g.reveal(player, &hand);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{B}").and(TAP),
        target_player_loses_1_and_reveals_hand,
        "{U}{B}, {T}: Target player loses 1 life and reveals their hand.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::THOUGHTCUTTER_AGENT
};

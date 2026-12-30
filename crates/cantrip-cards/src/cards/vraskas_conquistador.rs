use cantrip_api::*;
use cantrip_mechanics::effects::target_player_loses_n_life_you_gain_n;
use cantrip_mechanics::{targets, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "If you control a Vraska planeswalker" (CR 603.4): a planeswalker of the Vraska subtype controlled by the ability's controller,
/// so an opponent's Vraska does not count. As an intervening "if" it is asked as the ability would trigger and again as it resolves.
fn you_control_a_vraska(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Vraska)
    })
}

/// "Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target opponent loses 2 life and you gain 2
/// life." (CR 508.1m, 509.3a, 603.2, 603.4): the trigger is the attack or block, and the intervening "if" is checked as it triggers
/// and again as it resolves; the life is then the opponent's loss and the controller's gain of 2 (CR 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        target_player_loses_n_life_you_gain_n::<2>,
        "Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target opponent loses 2 life and you gain 2 life.",
    )
    .condition(you_control_a_vraska)
    .targets(&[targets::OPPONENT])],
    ..oracle::VRASKAS_CONQUISTADOR
};

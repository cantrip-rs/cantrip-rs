use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If that player has two or fewer cards in hand" (CR 603.4): checked as the step begins and again as it resolves.
fn active_player_has_two_or_fewer_cards(q: &dyn Query, _: &Asker) -> bool {
    cards_in_hand(q, q.state().turn.active) <= 2
}

/// Prickle Faeries: "Flying. At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand,
/// this creature deals 2 damage to them." (flying comes from the JSON)
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        |g, item| effects::damage_that_player(g, item, 2),
        "At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this creature deals 2 damage to them.",
    )
    .condition(active_player_has_two_or_fewer_cards)],
    ..oracle::PRICKLE_FAERIES
};

/// "When this Siege enters, target opponent discards two cards."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_player_discards::<2>,
        "When this Siege enters, target opponent discards two cards.",
    )
    .targets(&[targets::OPPONENT])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ELDRAINE
};

use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "If an opponent discarded a card this turn" (CR 603.4): whether any opponent of the controller has discarded a card this
/// turn, as the end step begins and as it resolves; one who discarded and has since left the game still counts.
fn opponent_discarded_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|p| history::cards_discarded_this_turn(q, p) > 0)
}

/// "Each opponent with no cards in hand loses 10 life." (CR 119.3): every opponent whose hand is empty as this resolves loses 10
/// together; an opponent still holding a card loses nothing.
fn each_opponent_with_no_cards_in_hand_loses_10(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = g.state().opponents(item.controller).filter(|&p| g.hand_of(p).is_empty()).map(|p| (p, 10)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_END_STEP,
            effects::draw_a_card_and_lose_1_life,
            "At the beginning of each end step, if an opponent discarded a card this turn, you draw a card and you lose 1 life.",
        )
        .condition(opponent_discarded_this_turn),
        ability(
            cost("{4}{B}{B}"),
            each_opponent_with_no_cards_in_hand_loses_10,
            "{4}{B}{B}: Each opponent with no cards in hand loses 10 life.",
        ),
    ],
    ..oracle::TINYBONES_TRINKET_THIEF
};

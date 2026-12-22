use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "If you control no permanents other than this enchantment and have no cards in hand": an intervening "if", asked as the upkeep
/// begins and again as the ability resolves (CR 603.4). Between the two you may hold either (the ruling).
fn nothing_else_and_no_hand(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).iter().all(|&id| id == asker.source) && q.hand_of(asker.controller).is_empty()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::you_win_the_game,
        "At the beginning of your upkeep, if you control no permanents other than this enchantment and have no cards in hand, you win the game.",
    )
    .condition(nothing_else_and_no_hand)],
    ..oracle::BARREN_GLORY
};

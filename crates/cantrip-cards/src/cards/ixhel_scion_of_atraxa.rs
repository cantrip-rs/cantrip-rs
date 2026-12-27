use cantrip_api::*;
use cantrip_mechanics::{library::exile_face_down_may_look_and_play, players::opponents_with_three_or_more_poison_counters, top_of_library, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "Each opponent who has three or more poison counters exiles the top card of their library face down. You may look at and play
/// those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast those
/// spells." (CR 406.3, 101.4, 305.1, 601.3, 609.4b): who has three is read as this resolves (CR 608.2h), and their top cards are
/// exiled together. The permission is this player's and lasts whatever becomes of Ixhel (CR 611.2a).
fn exile_their_top_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> =
        opponents_with_three_or_more_poison_counters(g, you).into_iter().flat_map(|player| top_of_library(g, player, 1)).collect();
    let grant = PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST };
    exile_face_down_may_look_and_play(g, &cards, you, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        exile_their_top_cards,
        "Corrupted \u{2014} At the beginning of your end step, each opponent who has three or more poison counters exiles the top card of their library face down. You may look at and play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast those spells.",
    )],
    ..oracle::IXHEL_SCION_OF_ATRAXA
};

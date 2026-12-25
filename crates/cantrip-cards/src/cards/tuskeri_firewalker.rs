use cantrip_api::*;
use cantrip_mechanics::{boast, library};
use cantrip_oracle as oracle;

/// "Boast — {1}: Exile the top card of your library. You may play that card this turn." (Activate only if this creature attacked
/// this turn and only once each turn.) The exile is Zuko, Exiled Prince's `exile_top_card_play_this_turn`; the timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}: Exile the top card of your library. You may play that card this turn. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}"),
        &[],
        library::exile_top_card_play_this_turn,
    )],
    ..oracle::TUSKERI_FIREWALKER
};

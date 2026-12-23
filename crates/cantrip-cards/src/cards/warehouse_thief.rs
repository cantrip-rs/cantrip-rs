use cantrip_api::*;
use cantrip_mechanics::{library, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP).and(sacrifice(1, filters::artifact_or_creature)),
        library::exile_top_card_play_until_end_of_next_turn,
        "{2}, {T}, Sacrifice an artifact or creature: Exile the top card of your library. Until the end of your next turn, you may play that card.",
    )],
    ..oracle::WAREHOUSE_THIEF
};

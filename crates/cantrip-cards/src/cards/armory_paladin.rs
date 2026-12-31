use cantrip_api::*;
use cantrip_mechanics::library::exile_top_card_play_until_end_of_next_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_AN_AURA_OR_EQUIPMENT_SPELL,
        exile_top_card_play_until_end_of_next_turn,
        "Whenever you cast an Aura or Equipment spell, exile the top card of your library. You may play that card until the end of your next turn.",
    )],
    ..oracle::ARMORY_PALADIN
};

use cantrip_api::*;
use cantrip_mechanics::{library, megamorph, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{R}")), "Megamorph {R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        library::exile_top_card_play_this_turn,
        "When this creature is turned face up, exile the top card of your library. Until end of turn, you may play that card.",
    )],
    ..oracle::IRE_SHAMAN
};

use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], library::search_for_a_card_to_hand_then_lose_life::<3>), ..oracle::GRIM_TUTOR };

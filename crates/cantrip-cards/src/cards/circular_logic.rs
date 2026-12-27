use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_per_card_in_your_graveyard, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_unless_pays_per_card_in_your_graveyard),
    madness: Some(mana("{U}")),
    ..oracle::CIRCULAR_LOGIC
};

use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_per_card_in_your_graveyard, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1} for each card in your graveyard." (CR 118.12a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_unless_pays_per_card_in_your_graveyard),
    ..oracle::RAKSHASAS_DISDAIN
};

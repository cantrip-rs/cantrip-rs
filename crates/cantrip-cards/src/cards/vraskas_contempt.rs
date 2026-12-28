use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature or planeswalker. You gain 2 life." (CR 701.13a, 119.3): the exile first, then the life. With its one
/// target illegal the spell does not resolve, so no life is gained (CR 608.2b and its ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::exile_target_card_and_gain_life::<2>),
    ..oracle::VRASKAS_CONTEMPT
};

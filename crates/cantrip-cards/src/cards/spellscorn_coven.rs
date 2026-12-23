use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The Adventure (CR 716).
pub static TAKE_IT_BACK: CardDef = CardDef { spell: spell(&[targets::SPELL], effects::return_target_spell_to_hand), ..oracle::TAKE_IT_BACK };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::each_opponent_discards_a_card, "When this creature enters, each opponent discards a card.")],
    adventure: Some(&TAKE_IT_BACK),
    ..oracle::SPELLSCORN_COVEN
};

pub static EXTRA: &[&CardDef] = &[&TAKE_IT_BACK];

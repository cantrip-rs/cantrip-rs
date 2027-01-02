use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD], delayed::return_first_target_with_haste_until_the_next_end_step),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::GRUESOME_ENCORE
};

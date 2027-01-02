use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        delayed::return_first_target_with_haste_until_the_next_end_step,
        "Whenever you cast a historic spell, return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. (Artifacts, legendaries, and Sagas are historic.)",
    )
    .targets(&[targets::NONLAND_PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::MOIRA_AND_TESHAR
};

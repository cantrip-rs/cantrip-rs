use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        effects::may_sacrifice_a_creature_when_you_do,
        "At the beginning of your first main phase, you may sacrifice a creature. When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name.",
    )],
    delayed: &[delayed_trigger(
        effects::name_a_nonland_card_first_target_discards_all_with_it,
        "When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CABAL_THERAPIST
};

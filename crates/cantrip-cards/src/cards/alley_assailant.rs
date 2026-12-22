use cantrip_api::*;
use cantrip_mechanics::{disguise, effects, mana, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::target_player_loses_n_life_you_gain_n::<3>,
        "When this creature is turned face up, target opponent loses 3 life and you gain 3 life.",
    )
    .targets(&[targets::OPPONENT])],
    ways: &[disguise::way(Cost::mana(mana("{4}{B}{B}")), "Disguise {4}{B}{B}")],
    ..oracle::ALLEY_ASSAILANT
};

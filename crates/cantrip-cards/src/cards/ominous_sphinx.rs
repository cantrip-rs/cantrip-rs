use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_DISCARD, effects::target_creature_gets::<-2, 0>, "Whenever you cycle or discard a card, target creature an opponent controls gets -2/-0 until end of turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::OMINOUS_SPHINX
};

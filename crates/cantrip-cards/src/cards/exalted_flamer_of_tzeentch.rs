use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Sorcerous Inspiration — At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your
        // hand." (CR 603.2c, 207.2c): the ability word is only a label.
        triggered(
            triggers::YOUR_UPKEEP,
            library::return_an_instant_or_sorcery_at_random_from_your_graveyard,
            "Sorcerous Inspiration — At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand.",
        ),
        // "Fire of Tzeentch — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent." (CR 120.3)
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::damage_each_opponent_n::<1>,
            "Fire of Tzeentch — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::EXALTED_FLAMER_OF_TZEENTCH
};

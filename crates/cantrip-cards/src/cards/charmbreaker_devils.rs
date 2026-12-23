use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand." (CR 603.2c)
        triggered(
            triggers::YOUR_UPKEEP,
            library::return_an_instant_or_sorcery_at_random_from_your_graveyard,
            "At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand.",
        ),
        // "Whenever you cast an instant or sorcery spell, this creature gets +4/+0 until end of turn." (CR 611.2a)
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::this_gets::<4, 0>,
            "Whenever you cast an instant or sorcery spell, this creature gets +4/+0 until end of turn.",
        ),
    ],
    ..oracle::CHARMBREAKER_DEVILS
};

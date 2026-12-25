use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When The Immortal Weapons enter, return target instant or sorcery card from your graveyard to your hand.")
            .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD]),
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            |g, item| effects::target_creature_gets_and_gains(g, item, 2, 0, Keyword::Menace),
            "Whenever you cast a noncreature spell, target creature gets +2/+0 and gains menace until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::THE_IMMORTAL_WEAPONS
};

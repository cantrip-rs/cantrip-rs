use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[
        ability(cost("{7}"), effects::untap_self, "{7}: Untap this creature."),
        triggered(
            triggers::THIS_ATTACKS_SUBJECT,
            effects::damage_first_target::<7>,
            "Whenever this creature attacks, it deals 7 damage to target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::MAGE_RING_RESPONDER
};

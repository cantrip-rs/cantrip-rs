use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, rampage, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        triggered(triggers::THIS_ATTACKS, effects::you_may_tap_targets, "Whenever this creature attacks, you may tap target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            effects::you_may_untap_it_and_remove_it_from_combat,
            "Whenever this creature becomes blocked, you may untap this creature and remove it from combat.",
        ),
    ],
    ..oracle::GUSTCLOAK_CAVALIER
};

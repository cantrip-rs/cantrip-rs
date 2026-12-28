use cantrip_api::*;
use cantrip_mechanics::{effects, fight, lands, targets, triggers, werewolves};
use cantrip_oracle as oracle;

/// "Target non-Werewolf creature you don't control" (CR 115.1, 109.5).
fn non_werewolf_creature_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_not_of_subtype::<{ lands::sub(Subtype::Werewolf) }>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TRANSFORMS,
            fight::may_have_this_fight_first_target,
            "Whenever this creature transforms into Ulrich, Uncontested Alpha, you may have it fight target non-Werewolf creature you don't control.",
        )
        .targets(&[target(non_werewolf_creature_you_dont_control)]),
        werewolves::transforms_after_two_spells("At the beginning of each upkeep, if a player cast two or more spells last turn, transform Ulrich."),
    ],
    ..oracle::ULRICH_UNCONTESTED_ALPHA
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_TRANSFORMS,
            effects::target_creature_gets::<4, 4>,
            "Whenever this creature enters or transforms into Ulrich of the Krallenhorde, target creature gets +4/+4 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        werewolves::transforms_after_no_spells(
            "At the beginning of each upkeep, if no spells were cast last turn, transform Ulrich of the Krallenhorde.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::ULRICH_OF_THE_KRALLENHORDE
};

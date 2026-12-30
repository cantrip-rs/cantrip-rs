use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, target creature an opponent controls gets -1/-1 until end of turn." (CR 611.2a, 603.3d)
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gets::<-1, -1>,
            "When this creature enters, target creature an opponent controls gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        // "Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard,
        // target creature that player controls gets -1/-1 until end of turn." The target is a creature the upkeep's subject controls
        // (`targets::creature_that_player_controls`); the "if" is an intervening-if (CR 603.4).
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            effects::target_creature_gets::<-1, -1>,
            "Delirium \u{2014} At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, target creature that player controls gets -1/-1 until end of turn.",
        )
        .targets(&[target(targets::creature_that_player_controls)])
        .condition(you_have_delirium),
    ],
    ..oracle::TOOTH_COLLECTOR
};

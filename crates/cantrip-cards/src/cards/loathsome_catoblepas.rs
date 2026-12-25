use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), combat::this_must_be_blocked_this_turn, "{2}{G}: This creature must be blocked this turn if able."),
        // "When this creature dies, target creature an opponent controls gets -3/-3 until end of turn." (CR 603.6c, 611.2a)
        triggered(
            triggers::THIS_DIES,
            effects::target_creature_gets::<-3, -3>,
            "When this creature dies, target creature an opponent controls gets -3/-3 until end of turn.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    lasting_rules: &[LastingRule { text: "This creature must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::LOATHSOME_CATOBLEPAS
};

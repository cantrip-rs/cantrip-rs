use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // One effect in two layers: the ability it has (CR 613.1f), then the bonus (CR 613.4c, 613.6).
    statics: &[
        static_ability(
            Layer::Ability,
            statics::itself_while_you_control_your_commander,
            statics::grant_delayed_ability,
            "Lieutenant — As long as you control your commander, this creature gets +2/+2 and has \"Whenever this creature attacks, it deals 7 damage to target creature defending player controls.\"",
        ),
        static_ability(
            Layer::PtModify,
            statics::itself_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant — As long as you control your commander, this creature gets +2/+2 and has \"Whenever this creature attacks, it deals 7 damage to target creature defending player controls.\"",
        )
        .continues(),
    ],
    delayed: &[triggered(
        triggers::THIS_ATTACKS_SUBJECT,
        effects::damage_first_target::<7>,
        "Whenever this creature attacks, it deals 7 damage to target creature defending player controls.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::TYRANTS_FAMILIAR
};

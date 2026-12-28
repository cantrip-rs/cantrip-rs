use cantrip_api::*;
use cantrip_mechanics::expend::expend;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you
/// control." (CR 603.1, 613.4c). The pump is for the attack's turn (CR 514.2) and reads the artifacts as the trigger resolves.
///
/// "Whenever you expend 6, gain control of up to one target artifact for as long as you control this creature." (CR 700.14,
/// 611.2b, 613.1b): the sixth total mana spent on spells this turn triggers it. The artifact is targeted (CR 115.1) and may be
/// left out; the control lasts while this creature stays under its controller's control (CR 611.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::this_gets_plus_x_plus_0_for_greatest_artifact_mana_value,
            "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control.",
        ),
        triggered(
            expend::<6>(),
            effects::gain_control_of_target_while_you_control_source,
            "Whenever you expend 6, gain control of up to one target artifact for as long as you control this creature. (You expend 6 as you spend your sixth total mana to cast spells during a turn.)",
        )
        .targets(&[targets::ARTIFACT.optional()]),
    ],
    ..oracle::PYRESWIPE_HAWK
};

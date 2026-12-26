use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::{INSTANT_OR_SORCERY_YOU_CAST, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, if it was kicked, return target creature an opponent controls to its owner's hand." The
/// trigger is put on the stack only when the creature was kicked (CR 603.4, 702.33d); the target is an opposing creature
/// (CR 115.1), returned to its owner's hand if still legal (CR 400.7, 608.2b).
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{U}")),
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When this creature enters, if it was kicked, return target creature an opponent controls to its owner's hand.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
        .condition(was_kicked),
        // "Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn." Each such spell adds its own.
        triggered(
            INSTANT_OR_SORCERY_YOU_CAST,
            effects::this_gets::<2, 0>,
            "Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.",
        ),
    ],
    ..oracle::GHITU_AMPLIFIER
};

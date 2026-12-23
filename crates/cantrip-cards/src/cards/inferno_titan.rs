use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one, two, or three targets" (CR 601.2d,
/// 603.3d): the targets and their shares, 1 at least each, are fixed as the trigger goes on the stack, and a target that has become
/// illegal by the time it resolves is left out with its share (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            effects::damage_divided_among_targets,
            "Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one, two, or three targets.",
        )
        .targets(&[targets::ANY.between(1, 3)])
        .divide(Divide { total: 3, reads: None }),
    ],
    ..oracle::INFERNO_TITAN
};

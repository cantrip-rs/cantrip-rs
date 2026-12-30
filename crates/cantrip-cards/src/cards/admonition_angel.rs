use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, you may exile target nonland permanent other than this creature." (CR 603.2,
/// 608.2d, 115.1): the target, other than this creature, is chosen as the trigger goes on the stack, and whether to exile it is
/// chosen as it resolves. The exiled permanent is remembered as exiled with this creature (CR 607.2a). If this creature has already
/// left when the ability resolves, the permanent is still exiled, and nothing returns it (the 2010-03-01 ruling).
///
/// "When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control."
/// (CR 603.10a, 607.2a): the shared return of the cards exiled with this creature, `effects::return_exiled_to_battlefield`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LANDFALL,
            effects::may_exile_first_target_with_this,
            "Landfall \u{2014} Whenever a land you control enters, you may exile target nonland permanent other than this creature.",
        )
        .targets(&[target(targets::other_nonland_permanent_filter)]),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control.",
        ),
    ],
    ..oracle::ADMONITION_ANGEL
};

use cantrip_api::*;
use cantrip_mechanics::copy::create_token_copy_of_target;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, if it was kicked, create a token that's a copy of target creature you control." The trigger is put
/// on the stack only when the creature was kicked (CR 603.4, 702.33d). The target is a creature its controller controls (CR 115.1),
/// which may be the Hydromancer itself; a token copy of the chosen creature is made if it is still legal (CR 707.2, 111.1, 608.2b).
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{U}")),
    abilities: &[triggered(
        THIS_ENTERS,
        create_token_copy_of_target,
        "When this creature enters, if it was kicked, create a token that's a copy of target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])
    .condition(was_kicked)],
    ..oracle::ELVISH_HYDROMANCER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, up to five target creatures each get -1/-1 until end of turn." (CR 603.2, 601.2c, 611.2a):
/// zero to five creatures are chosen as the trigger goes on the stack; each still-legal target gets -1/-1 as it resolves, as one
/// instruction, and the choice of fewer than five is allowed by "up to".
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::targets_get::<-1, -1>,
        "Whenever this creature attacks, up to five target creatures each get -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, 5)])],
    ..oracle::NEFASHU
};

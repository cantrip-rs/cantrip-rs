use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// "Reiterating Bolt deals 3 damage to target creature or planeswalker." (CR 120.3). "Replicate—Pay {E}{E}{E}" (CR 702.56a, 107.14) is
/// an additional cost paid in energy alone, any number of times, and never in mana.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_first_target::<3>),
    kicker: multikicker_cost(Cost::pay_energy(3)),
    abilities: &[replicate::trigger("Replicate\u{2014}Pay {E}{E}{E}. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::REITERATING_BOLT
};

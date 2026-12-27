use cantrip_api::*;
use cantrip_mechanics::{effects, reinforce, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn." (CR 611.2a): an instant with one target creature.
/// "Reinforce 1—{1}{G} ({1}{G}, Discard this card: Put a +1/+1 counter on target creature.)" (CR 702.77a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<3, 3>),
    abilities: &[reinforce::ability::<1>(
        mana("{1}{G}"),
        "Reinforce 1—{1}{G} ({1}{G}, Discard this card: Put a +1/+1 counter on target creature.)",
    )],
    ..oracle::EARTHBRAWN
};

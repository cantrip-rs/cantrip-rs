use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, reinforce};
use cantrip_oracle as oracle;

/// "Elemental spells and Warrior spells you cast cost {1} less to cast" (CR 601.2f). The Banneret does not reduce its own cast:
/// while it is cast it is on the stack, not the battlefield, so it costs {1}{R}. "Reinforce 1—{1}{R}" (CR 702.77a) works from hand.
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_subtype_spells_you_cast::<1, { lands::sub(Subtype::Elemental) }, { lands::sub(Subtype::Warrior) }>],
    abilities: &[reinforce::ability::<1>(mana("{1}{R}"), "Reinforce 1—{1}{R} ({1}{R}, Discard this card: Put a +1/+1 counter on target creature.)")],
    ..oracle::BRIGHTHEARTH_BANNERET
};

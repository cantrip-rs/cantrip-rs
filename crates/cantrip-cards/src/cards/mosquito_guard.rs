use cantrip_api::*;
use cantrip_mechanics::reinforce;
use cantrip_oracle as oracle;

/// "Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)" (CR 702.77a).
/// First strike is the keyword in the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[reinforce::ability::<1>(
        mana("{1}{W}"),
        "Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)",
    )],
    ..oracle::MOSQUITO_GUARD
};

use cantrip_api::*;
use cantrip_mechanics::reinforce;
use cantrip_oracle as oracle;

/// "Reinforce 2—{2}{W} ({2}{W}, Discard this card: Put two +1/+1 counters on target creature.)" (CR 702.77a).
pub static CARD: CardDef = CardDef {
    abilities: &[reinforce::ability::<2>(
        mana("{2}{W}"),
        "Reinforce 2—{2}{W} ({2}{W}, Discard this card: Put two +1/+1 counters on target creature.)",
    )],
    ..oracle::BURRENTON_BOMBARDIER
};

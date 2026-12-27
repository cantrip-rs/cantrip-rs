use cantrip_api::*;
use cantrip_mechanics::{effects, reinforce, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying." An instant whose one target is a creature with flying, as the layers give it now.
/// "Reinforce 2—{2}{G} ({2}{G}, Discard this card: Put two +1/+1 counters on target creature.)" (CR 702.77a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::destroy_first_target),
    abilities: &[reinforce::ability::<2>(
        mana("{2}{G}"),
        "Reinforce 2—{2}{G} ({2}{G}, Discard this card: Put two +1/+1 counters on target creature.)",
    )],
    ..oracle::FOWL_STRIKE
};

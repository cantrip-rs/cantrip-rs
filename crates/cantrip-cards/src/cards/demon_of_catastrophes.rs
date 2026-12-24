use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature" (CR 601.2b, 118.8, 701.21a): a creature the caster controls,
/// chosen as the spell is cast. It cannot be cast with no creature of the caster's own to give up.
pub static CARD: CardDef = CardDef {
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::DEMON_OF_CATASTROPHES
};

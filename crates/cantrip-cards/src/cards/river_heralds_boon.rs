use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature and a +1/+1 counter on up to one target Merfolk." (CR 115.1, 601.2c, 122.1a): two target
/// slots. The creature is any creature (`targets::CREATURE`); the Merfolk is any Merfolk under any player's control, possibly the
/// same object as the creature or as the first slot (`targets::permanent_of_subtype`), and may be left empty. Each slot's legal
/// target gets its counter, the same object counting twice if both slots name it (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE, target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Merfolk) }>).between(0, 1)],
        effects::plus_one_counter_on_each_target,
    ),
    ..oracle::RIVER_HERALDS_BOON
};

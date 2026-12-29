use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(remove_kind_counters_among(CounterKind::PlusOne, 1, targets::filters::creature)),
        effects::damage_first_target::<2>,
        "{T}, Remove a +1/+1 counter from a creature you control: This creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BOLRAC_CLAN_CRUSHER
};

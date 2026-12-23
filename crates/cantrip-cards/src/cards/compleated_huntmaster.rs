use cantrip_api::*;
use cantrip_mechanics::{targets::filters, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(Cost::sacrifice(1, filters::another_creature_or_artifact)),
        tokens::incubate_n::<3>,
        "{1}, {T}, Sacrifice another creature or artifact: Incubate 3.",
    )],
    ..oracle::COMPLEATED_HUNTMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

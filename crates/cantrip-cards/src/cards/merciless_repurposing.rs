use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature. Incubate 3."
fn exile_then_incubate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    tokens::incubate_n::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_then_incubate),
    ..oracle::MERCILESS_REPURPOSING
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

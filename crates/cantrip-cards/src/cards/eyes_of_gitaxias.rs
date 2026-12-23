use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Incubate 3. Draw a card." The Incubator is made first, then the card drawn (CR 608.2c, 701.53a).
fn incubate_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::incubate_n::<3>(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], incubate_then_draw),
    ..oracle::EYES_OF_GITAXIAS
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

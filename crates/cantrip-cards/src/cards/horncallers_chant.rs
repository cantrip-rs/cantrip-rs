use cantrip_api::*;
use cantrip_mechanics::{populate, tokens};
use cantrip_oracle as oracle;

/// "Create a 4/4 green Rhino creature token with trample, then populate." (CR 111.1, 701.36a): the Rhino is made first, so it is
/// one of the creature tokens populate chooses from.
fn create_rhino_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RHINO, 1)?;
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_rhino_then_populate),
    ..oracle::HORNCALLERS_CHANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO];

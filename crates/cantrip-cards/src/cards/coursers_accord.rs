use cantrip_api::*;
use cantrip_mechanics::{populate, tokens};
use cantrip_oracle as oracle;

/// "Create a 3/3 green Centaur creature token, then populate." (CR 111.1, 701.36a): the Centaur is made first, so it is one of the
/// creature tokens populate chooses from (CR 608.2c, 701.36a).
fn create_centaur_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GREEN_CENTAUR, 1)?;
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_centaur_then_populate),
    ..oracle::COURSERS_ACCORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_CENTAUR];

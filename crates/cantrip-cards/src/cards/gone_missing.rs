use cantrip_api::*;
use cantrip_mechanics::{library, targets, tokens};
use cantrip_oracle as oracle;

/// "Put target permanent on top of its owner's library. Investigate." (CR 400.7, 701.16a): the Clue is the spell's
/// controller's, also when the permanent was a token, which ceases to exist. An illegal target does nothing at all (CR 608.2b), so no
/// Clue is made.
fn put_on_top_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::put_targets_on_top_of_their_owners_libraries(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], put_on_top_then_investigate),
    ..oracle::GONE_MISSING
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

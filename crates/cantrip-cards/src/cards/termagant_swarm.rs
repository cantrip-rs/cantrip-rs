use cantrip_api::*;
use cantrip_mechanics::ravenous;
use cantrip_mechanics::tokens::{self, TYRANID};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "Death Frenzy \u{2014} When this creature dies, create a number of 1/1 green Tyranid creature tokens equal to this creature's
/// power." The power is the last known power (CR 608.2h), so a creature that dies with 0 power makes no token.
fn create_tyranids(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_equal_to_last_known_power(g, item, &TYRANID, false)
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Termagant Swarm enters, if X is 5 or more, draw a card."),
        triggered(THIS_DIES, create_tyranids, "Death Frenzy \u{2014} When this creature dies, create a number of 1/1 green Tyranid creature tokens equal to this creature's power."),
    ],
    ..oracle::TERMAGANT_SWARM
};

pub static EXTRA: &[&CardDef] = &[&TYRANID];

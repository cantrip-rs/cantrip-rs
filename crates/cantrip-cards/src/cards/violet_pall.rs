use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. Create a 1/1 black Faerie Rogue creature token with flying." (CR 115.1, 701.8a, 111.1): the token
/// is created whether or not the creature was destroyed, but not when the spell has no legal target left (CR 608.2b).
fn destroy_and_create_faerie_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    tokens::create_faerie_rogues::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], destroy_and_create_faerie_rogue),
    ..oracle::VIOLET_PALL
};

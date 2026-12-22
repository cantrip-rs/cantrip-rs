use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target attacking creature on the bottom of its owner's library. Its controller gains life equal to its toughness": both the
/// controller and the toughness are as they last were on the battlefield (CR 608.2h). The library is its owner's (CR 400.3). With no
/// legal target nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.put_into_library(&[creature], LibraryPlace::Bottom);
    effects::gain_life_equal_to_toughness_of(g, controller, creature)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effect),
    ..oracle::CONDEMN
};

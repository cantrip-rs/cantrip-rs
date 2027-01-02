use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return it to the battlefield under its owner's control" (CR 110.2a, 400.7, 603.10a): the card the creature became in the
/// graveyard returns untapped. It is a new object with none of what the spell gave it (the ruling), and a token has ceased to
/// exist (CR 111.7).
fn return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_what_it_became(g, item.object, false, &[])?;
    Ok(())
}

/// "Until end of turn, target creature gets +2/+0 and gains 'When this creature dies, ...'" (CR 611.2a, 613.1f): the granted
/// ability is the creature's, so its controller is the creature's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_dies_trigger::<2, 0, 0>),
    delayed: &[triggered(THIS_DIES, return_it, "When this creature dies, return it to the battlefield under its owner's control.")],
    ..oracle::DEMONIC_GIFTS
};

use cantrip_api::*;
use cantrip_mechanics::{
    attach::tap_enchanted,
    effects, targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

/// "When this Aura enters, tap enchanted creature and you become the monarch." The Aura's controller
/// becomes the monarch even if the creature is tapped already (CR 608.2c, 726.1).
fn tap_enchanted_and_become_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_enchanted(g, item)?;
    effects::become_monarch(g, item)
}

/// "Enchanted creature doesn't untap during its controller's untap step unless that player is the monarch" (CR 502.3): the ban
/// is a rule of the Aura's, held while the creature's controller is not the monarch. It is read at each untap step,
/// so the creature untaps normally once its controller has become the monarch.
fn attached_creature_unless_its_controller_is_the_monarch(q: &dyn Query, asker: &Asker, affected: ObjectId) -> bool {
    q.obj(asker.source).attached_to == Some(affected) && !q.state().player(q.controller(affected)).monarch
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        THIS_ENTERS,
        tap_enchanted_and_become_the_monarch,
        "When this Aura enters, tap enchanted creature and you become the monarch.",
    )],
    untap_bans: &[attached_creature_unless_its_controller_is_the_monarch],
    ..oracle::FALL_FROM_FAVOR
};

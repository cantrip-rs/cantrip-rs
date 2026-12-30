use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

static TRANSFORM: Question = Question::new(
    "TransformSoulSeizer",
    "transform this creature?",
    "If you do, attach it to the chosen creature",
    "Transform",
    "Don't transform",
);

/// "When this creature deals combat damage to a player, you may transform it. If you do, attach it to target creature that player
/// controls" (CR 603.3d, 608.2c-d, 701.27a, 701.3a). With the target illegal the ability does not
/// resolve, and nothing transforms (CR 608.2b, ruling 2011-01-22). What is attached is the Aura Ghastly Haunting, in the same
/// resolution, before state-based actions look at it (CR 704.4, 704.5m). A second ability of the same creature (Strionic Resonator)
/// can't transform it again, so it doesn't move the Aura (`effects::did_transform_self`).
/// The ability's controller may do this even while another player controls the creature: neither instruction asks for control of it (CR 603.3a,
/// 701.27a, 701.3a).
fn transform_and_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TRANSFORM))? && effects::did_transform_self(g, item)? {
        g.end_sentence();
        for creature in targets::legal_objects(g, item) {
            g.attach(item.object, creature);
        }
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[control_changing(attach::attached_object, "You control enchanted creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::GHASTLY_HAUNTING
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        transform_and_attach,
        "When this creature deals combat damage to a player, you may transform it. If you do, attach it to target creature that player controls.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    back: Some(&BACK),
    ..oracle::SOUL_SEIZER
};

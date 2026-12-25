use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Creatures enchanted player controls attack each combat if able." (CR 508.1d): a rule of this Aura's and no ability the creatures
/// have (CR 613.11), so a creature that has lost its abilities attacks too. That player still chooses what each one attacks.
fn enchanted_player_controls_it(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.obj(asker.source).attached_player == Some(q.controller(creature))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    attack_requirements: &[enchanted_player_controls_it],
    ..oracle::CURSE_OF_THE_NIGHTLY_HUNT
};

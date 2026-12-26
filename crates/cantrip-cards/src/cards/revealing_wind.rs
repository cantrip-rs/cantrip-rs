use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

const LOOK: Question = Question::new(
    "LookAtFaceDownCreatures",
    "look at each face-down creature that's attacking or blocking?",
    "Chosen as the spell resolves",
    "Look at them",
    "Don't",
);

/// "Prevent all combat damage that would be dealt this turn. You may look at each face-down creature that's attacking or blocking"
/// (CR 615.1, 708.5, 506.4): the spell's controller alone sees them, those attacking or blocking as it resolves, whoever controls them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_this_turn(g, item, 0);
    let face_down: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.obj(id).face_down && (g.is_attacking(id) || g.is_blocking(id)))
        .collect();
    if !face_down.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&LOOK))? {
        g.look_at(item.controller, &face_down);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::REVEALING_WIND
};

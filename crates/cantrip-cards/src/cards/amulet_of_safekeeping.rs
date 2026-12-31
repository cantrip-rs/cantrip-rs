use cantrip_api::*;
use cantrip_mechanics::statics::{creature_tokens, plus_pt};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you become the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): you as a player, not a
/// permanent of yours; each such spell or ability triggers it.
fn you_targeted_by_an_opponent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if !matches!(event, Event::BecameTarget { target: Target::Player(_), .. }) {
        return None;
    }
    triggers::you_or_your_permanent_targeted_by_an_opponent(q, source, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, you_targeted_by_an_opponent),
        triggers::counter_that_spell_or_ability_unless_its_controller_pays::<1>,
        "Whenever you become the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.",
    )],
    statics: &[static_ability(Layer::PtModify, creature_tokens, plus_pt::<-1, 0>, "Creature tokens get -1/-0.")],
    ..oracle::AMULET_OF_SAFEKEEPING
};

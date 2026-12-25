use cantrip_api::*;
use cantrip_mechanics::{attractions, statics};
use cantrip_oracle as oracle;

/// "As long as you've visited an Attraction this turn" (CR 611.3a, 701.52a), "you" the player who controls it: about this
/// creature alone, and asked again whenever characteristics are computed.
fn itself_once_you_have_visited(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && attractions::visited_this_turn(q.history(), q.state().obj(source).controller) > 0
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_once_you_have_visited,
        statics::have_indestructible,
        "As long as you've visited an Attraction this turn, this creature has indestructible.",
    )],
    abilities: &[attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION],
    ..oracle::SOUL_SWINDLER
};

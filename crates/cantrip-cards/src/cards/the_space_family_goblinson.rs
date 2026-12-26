use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as you've rolled three or more dice this turn" (CR 706.2, 604.1): counted from the turn's rolls, those made before this
/// creature came to the battlefield among them, whatever their sides. A die ignored counts as never rolled (CR 706.6).
fn rolled_three_or_more_dice(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.history().count(EventQuery::kind(EventMask::DIE_ROLLED).player(q.controller(source)).this_turn()) >= 3
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        rolled_three_or_more_dice,
        statics::have_trample,
        "The Space Family Goblinson has trample as long as you've rolled three or more dice this turn.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die),
        effects::plus_one_counter_on_this,
        "Whenever you roll a die, put a +1/+1 counter on The Space Family Goblinson.",
    )],
    ..oracle::THE_SPACE_FAMILY_GOBLINSON
};

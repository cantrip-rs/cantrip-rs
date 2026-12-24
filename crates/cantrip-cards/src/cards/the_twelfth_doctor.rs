use cantrip_api::*;
use cantrip_mechanics::{demonstrate, effects, obj_cast_from_your_hand, statics, triggers};
use cantrip_oracle as oracle;

/// A spell `player` cast from anywhere other than their own hand (CR 601.2a, 400.3), of a cast in the history.
fn cast_from_elsewhere(view: &dyn LayerQuery, cast: &Cast, player: PlayerId) -> bool {
    !(cast.from == ZoneKind::Hand && view.state().obj(cast.spell).owner == player)
}

/// "The first spell you cast from anywhere other than your hand each turn" (CR 601.2a, 601.2i): spells cast from your hand before
/// it do not count, and one cast from another player's hand does (CR 400.3).
fn first_spell_you_cast_from_elsewhere(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let s = view.state();
    !obj_cast_from_your_hand(s.obj(affected), s.obj(source).controller)
        && statics::first_such_spell_you_cast_this_turn(view, source, affected, cast_from_elsewhere)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COPIED, triggers::you_copy_a_spell),
        effects::plus_one_counter_on_this,
        "Whenever you copy a spell, put a +1/+1 counter on The Twelfth Doctor.",
    )],
    delayed: &[demonstrate::trigger("Demonstrate (When you cast that spell, you may copy it. If you do, choose an opponent to also copy it. A copy of a permanent spell becomes a token.)")],
    statics: &[static_ability(
        Layer::Ability,
        first_spell_you_cast_from_elsewhere,
        statics::grant_delayed_ability,
        "The first spell you cast from anywhere other than your hand each turn has demonstrate.",
    )
    .everywhere()],
    ..oracle::THE_TWELFTH_DOCTOR
};

use cantrip_api::*;
use cantrip_mechanics::{history, obj_cast_from_your_hand, statics, triggers};
use cantrip_oracle as oracle;

/// "During your turn, spells you cast from your hand with mana value X or less ... where X is the total amount of life your
/// opponents have lost this turn" (CR 601.2i, 202.3, 119.3): a spell this permanent's controller cast from their own hand on their
/// turn. X is asked whenever characteristics are computed: the life each opponent lost, whatever they gained, one who has left the
/// game among them. The {X} of a spell on the stack counts as chosen (CR 202.3e).
fn cheap_enough_spell_you_cast_from_your_hand_on_your_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    let s = view.state();
    let you = s.obj(source).controller;
    s.turn.active == you
        && obj_cast_from_your_hand(s.obj(affected), you)
        && statics::spell_you_cast(view, source, affected)
        && view.mana_value(affected, chars) <= history::life_lost_by_opponents_this_turn(s, view.history(), you)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        cheap_enough_spell_you_cast_from_your_hand_on_your_turn,
        statics::grant_delayed_ability,
        "Mark of Chaos Ascendant \u{2014} During your turn, spells you cast from your hand with mana value X or less have cascade, where X is the total amount of life your opponents have lost this turn.",
    )
    .everywhere()],
    ..oracle::ABADDON_THE_DESPOILER
};

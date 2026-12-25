use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "The first spell you cast each turn" (CR 601.2i): a spell this permanent's controller cast, with no other they cast before it
/// this turn, whether or not this permanent was there to see that one: the enchantment itself, cast this turn, was the first.
fn first_spell_you_cast_this_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = view.state().obj(source).controller;
    statics::spell_you_cast(view, source, affected) && view.history().casts_by(you).next().is_none_or(|first| first.spell == affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        first_spell_you_cast_this_turn,
        statics::grant_delayed_ability,
        "The first spell you cast each turn has cascade.",
    )
    .everywhere()],
    ..oracle::MAELSTROM_NEXUS
};

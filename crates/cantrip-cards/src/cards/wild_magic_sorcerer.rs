use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "The first spell you cast from exile each turn" (CR 601.2a, 601.2i): a spell cast from exile by this creature's controller, with no
/// spell they cast from exile this turn before it - one cast before the creature came included, one cast from elsewhere not counting.
/// Asked of this turn's casts, which hold a spell once it is cast.
fn first_spell_you_cast_from_exile(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let spell = view.state().obj(affected);
    spell.cast_from == Some(ZoneKind::Exile)
        && statics::spell_you_cast(view, source, affected)
        && view.history().casts_by(view.state().obj(source).controller).find(|c| c.from == ZoneKind::Exile).is_none_or(|first| first.spell == affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        first_spell_you_cast_from_exile,
        statics::grant_delayed_ability,
        "The first spell you cast from exile each turn has cascade.",
    )
    .everywhere()],
    ..oracle::WILD_MAGIC_SORCERER
};

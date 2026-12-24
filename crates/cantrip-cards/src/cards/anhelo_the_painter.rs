use cantrip_api::*;
use cantrip_mechanics::{casualty, statics};
use cantrip_oracle as oracle;

/// An instant or sorcery spell as it was cast (CR 601.2i), of a cast in the history.
fn instant_or_sorcery_spell(_: &dyn LayerQuery, cast: &Cast, _: PlayerId) -> bool {
    cast.is(CardType::Instant) || cast.is(CardType::Sorcery)
}

/// "The first instant or sorcery spell you cast each turn" (CR 601.2i): one cast this turn before Anhelo entered was the first.
fn first_instant_or_sorcery_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
        && statics::first_such_spell_you_cast_this_turn(view, source, affected, instant_or_sorcery_spell)
}

/// "The first instant or sorcery spell you cast each turn has casualty 2" (CR 702.153, 604.1): that spell has the casualty ability
/// while Anhelo is on the battlefield, and copies itself when that casualty is paid (CR 702.153a, 707.10).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    delayed: &[casualty::granted::<2>("Casualty 2 (As you cast that spell, you may sacrifice a creature with power 2 or greater. When you do, copy the spell and you may choose new targets for the copy.)")],
    statics: &[static_ability(Layer::Ability, first_instant_or_sorcery_you_cast, statics::grant_delayed_ability, "The first instant or sorcery spell you cast each turn has casualty 2.").everywhere()],
    ..oracle::ANHELO_THE_PAINTER
};

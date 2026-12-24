use cantrip_api::*;
use cantrip_mechanics::{casualty, effects, statics, triggers};
use cantrip_oracle as oracle;

/// A nonlegendary artifact spell as it was cast (CR 601.2i, 205.4a), of a cast in the history.
fn nonlegendary_artifact_spell(view: &dyn LayerQuery, cast: &Cast, _: PlayerId) -> bool {
    cast.is(CardType::Artifact) && !statics::supertypes_as_cast(view, cast).legendary
}

/// "The first nonlegendary artifact spell you cast each turn" (CR 205.4a, 601.2i): a legendary artifact spell neither is it nor
/// takes its place, and one cast this turn before Ashad entered was it.
fn first_nonlegendary_artifact_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Artifact)
        && !chars.supertypes.legendary
        && statics::first_such_spell_you_cast_this_turn(view, source, affected, nonlegendary_artifact_spell)
}

/// "The first nonlegendary artifact spell you cast each turn has casualty 2" (CR 702.153, 604.1): that spell has the casualty ability
/// while Ashad is on the battlefield; the copy of a permanent spell becomes a token as it resolves (CR 707.10f).
pub static CARD: CardDef = CardDef {
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    delayed: &[casualty::granted::<2>("Casualty 2 (As you cast it, you may sacrifice a creature with power 2 or greater. When you do, copy it. A copy of an artifact spell becomes a token.)")],
    statics: &[static_ability(Layer::Ability, first_nonlegendary_artifact_you_cast, statics::grant_delayed_ability, "The first nonlegendary artifact spell you cast each turn has casualty 2.").everywhere()],
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_ANOTHER_CREATURE,
        effects::plus_one_counter_on_this,
        "Whenever you sacrifice another creature, put a +1/+1 counter on Ashad.",
    )],
    ..oracle::ASHAD_THE_LONE_CYBERMAN
};

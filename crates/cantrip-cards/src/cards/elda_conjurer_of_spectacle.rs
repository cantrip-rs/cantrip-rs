use cantrip_api::*;
use cantrip_mechanics::{demonstrate, statics};
use cantrip_oracle as oracle;

/// A nonlegendary creature spell as it was cast (CR 601.2i, 205.4a), of a cast in the history.
fn nonlegendary_creature_spell(view: &dyn LayerQuery, cast: &Cast, _: PlayerId) -> bool {
    cast.is(CardType::Creature) && !statics::supertypes_as_cast(view, cast).legendary
}

/// "The first nonlegendary creature spell you cast each turn" (CR 601.2i): legendary creature spells and noncreature spells cast
/// before it do not count.
fn first_nonlegendary_creature_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature)
        && !chars.supertypes.legendary
        && statics::first_such_spell_you_cast_this_turn(view, source, affected, nonlegendary_creature_spell)
}

pub static CARD: CardDef = CardDef {
    delayed: &[demonstrate::trigger("Demonstrate (When you cast that spell, you may copy it. If you do, choose an opponent to also copy it. Each copy becomes a token.)")],
    statics: &[static_ability(
        Layer::Ability,
        first_nonlegendary_creature_spell_you_cast,
        statics::grant_delayed_ability,
        "The first nonlegendary creature spell you cast each turn has demonstrate.",
    )
    .everywhere()],
    ..oracle::ELDA_CONJURER_OF_SPECTACLE
};

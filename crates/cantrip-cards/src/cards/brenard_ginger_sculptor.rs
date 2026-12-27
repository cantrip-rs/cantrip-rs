use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

const FOODS_AND_GOLEMS: &str = "Each creature you control that's a Food or a Golem gets +2/+2 and has trample.";

/// The ability each token copy has by the copy's exception (CR 707.9a), the one a Food token has (CR 111.10b). Not a card anyone plays:
/// a definition for the exception's ability to be referred to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Brenard, Ginger Sculptor (copy exception)",
    abilities: &[ability(cost("{2}, {T}").and(SACRIFICE_THIS), effects::gain_three_life, "{2}, {T}, Sacrifice this token: You gain 3 life.")],
    ..CardDef::BLANK
};

fn food_or_golem_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    so_far.is(CardType::Creature)
        && q.controller(affected) == q.controller(source)
        && (so_far.has_subtype(words.subtype(Subtype::Food)) || so_far.has_subtype(words.subtype(Subtype::Golem)))
}

fn may_exile_to_bake_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if effects::may_exile_that_creature(g, item)?.is_empty() {
        return Ok(());
    }
    let words = g.words(item.object);
    let food_ability = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    let values = g
        .copiable_values(creature)
        .sized(1, 1)
        .with_subtype(words.subtype(Subtype::Food))
        .with_subtype(words.subtype(Subtype::Golem))
        .with_type(CardType::Artifact)
        .with_type(CardType::Creature)
        .with_ability(food_ability);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// The token copies the creature as it last was on the battlefield (CR 707.2, 608.2h), except that it is 1/1, a Food, a Golem, an artifact
/// and a creature besides what it was, and has the Food ability (CR 707.9a-b): a copy of the token has all of that. Nothing is
/// made unless the creature's card was exiled (CR 118.12). A creature that is a Food or a Golem or both gets +2/+2 once.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        may_exile_to_bake_a_copy,
        "Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's a 1/1 Food Golem artifact creature in addition to its other types and it has \"{2}, {T}, Sacrifice this token: You gain 3 life.\"",
    )],
    statics: &[
        static_ability(Layer::Ability, food_or_golem_creatures_you_control, statics::have_trample, FOODS_AND_GOLEMS),
        static_ability(Layer::PtModify, food_or_golem_creatures_you_control, statics::plus_pt::<2, 2>, FOODS_AND_GOLEMS).continues(),
    ],
    ..oracle::BRENARD_GINGER_SCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

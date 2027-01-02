use cantrip_api::*;
use cantrip_mechanics::statics::{self, other_of_subtype_you_control};
use cantrip_mechanics::{effects, lands, prevention, triggers};
use cantrip_oracle as oracle;

const WARD: AbilityDef = triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)");

/// The ability each token copy has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for the exception's
/// ability to be referred to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Shelob, Child of Ungoliant (copy exception)",
    abilities: &[ability(cost("{2}, {T}").and(SACRIFICE_THIS), effects::gain_three_life, "{2}, {T}, Sacrifice this token: You gain 3 life.")],
    ..CardDef::BLANK
};

/// "Whenever another creature dealt damage this turn by a Spider you controlled dies" (CR 603.10a, 120.3): the creature as it last was
/// on the battlefield, not Shelob itself; the Spider and its controller as they were when it dealt that damage, read from the history
/// (CR 120.3, 609.7), "Spider" through the text's words (CR 612.2). A Spider is a permanent (CR 109.2), not a Spider card or spell.
fn a_creature_bitten_by_your_spider_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let died = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| q.chars(old).is(CardType::Creature))?;
    let spider = q.words(me.source).subtype(Subtype::Spider);
    q.history()
        .damage_dealt()
        .any(|d| {
            d.amount > 0
                && d.target == Target::Object(died)
                && d.controller == me.controller
                && prevention::is_a_permanent_as_a_source(q, d.source)
                && d.chars(q).has_subtype(spider)
        })
        .then_some(())?;
    Fired::about(Target::Object(died))
}

/// "Create a token that's a copy of that creature, except it's a Food artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life,\"
/// and it loses all other card types" (CR 707.2, 707.9a-b, 205.1a): the creature as it last existed (CR 608.2h), its only card type
/// artifact and its only subtype Food (the ruling: all other card types and subtypes are lost), with the ability.
fn create_a_food_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let food = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    let values = g
        .copiable_values(creature)
        .typed(TypeSet::of(&[CardType::Artifact]), SubtypeSet::of(&[Subtype::Food]))
        .with_ability(food);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

fn have_deathtouch_and_ward(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_deathtouch(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

/// Deathtouch is a core keyword (CR 702.2). "Other Spiders you control have deathtouch and ward {2}" (CR 613.1f): ward is a
/// triggered ability each of them has of its own (CR 702.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        WARD,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_bitten_by_your_spider_dies),
            create_a_food_copy,
            "Whenever another creature dealt damage this turn by a Spider you controlled dies, create a token that's a copy of that creature, except it's a Food artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life,\" and it loses all other card types.",
        ),
    ],
    delayed: &[WARD],
    statics: &[static_ability(
        Layer::Ability,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Spider) }>,
        have_deathtouch_and_ward,
        "Other Spiders you control have deathtouch and ward {2}.",
    )],
    ..oracle::SHELOB_CHILD_OF_UNGOLIANT
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];

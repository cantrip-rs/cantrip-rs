use cantrip_api::*;
use cantrip_mechanics::{animate, effects, escape, exile_this_then_return_it_transformed, haste_until_end_of_turn, lands, mana, targets, tokens, Animation};
use cantrip_oracle as oracle;

/// The slot for one opponent of "for each opponent, up to one target noncreature artifact they control" (CR 601.2c, 115.1).
fn noncreature_artifact_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Artifact) && !c.is(CardType::Creature)
    })
}

const FOR_EACH_OPPONENT: TargetSpec = target(noncreature_artifact_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Noncreature artifact {player} controls");

/// "[It] becomes a 0/4 Wall artifact creature with defender for as long as you control this Saga" (CR 205.1b, 611.2b): it keeps its
/// other types and its abilities. Nothing happens if the Saga is no longer its controller's by then (the 2023-11-10 ruling).
fn become_walls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wall = [g.words(item.object).subtype(Subtype::Wall)];
    let form = Animation {
        power: 0,
        toughness: 4,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &wall,
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Defender]),
        ability: None,
    };
    let artifacts = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &artifact in &artifacts {
            animate(g, item.object, artifact, &form, Duration::WhileSourceControlled);
        }
    });
    Ok(())
}

/// "Create a 3/3 green Dinosaur creature token with trample. It gains haste until end of turn." (CR 111.1, 702.10): the haste is
/// given to the token made, every one if a replacement made more.
fn create_a_hasty_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::GREEN_DINOSAUR_TRAMPLE, 1)?;
    g.end_sentence();
    instruction(g, |g| {
        for &dinosaur in &made {
            haste_until_end_of_turn(g, item.object, dinosaur);
        }
    });
    Ok(())
}

fn destroy_all_walls_then_return_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_of_subtype::<{ lands::sub(Subtype::Wall) }>(g, item)?;
    exile_this_then_return_it_transformed(g, item)
}

/// "Each Dinosaur card in your graveyard has escape. The escape cost is equal to the card's mana cost plus exile three other cards
/// from your graveyard" (CR 702.138a, 113.6): a card with no mana cost has none to pay and can't be cast this way (CR 118.6).
fn escape_cost(q: &dyn Query, asker: &Asker, card: ObjectId, caster: PlayerId) -> Option<Cost> {
    if caster != asker.controller {
        return None;
    }
    let c = q.chars(card);
    let def = q.card(c.card);
    (def.has_cost && c.has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur))).then(|| escape::cost(def.cost, 3))
}

pub static BACK: CardDef = CardDef {
    granted_ways: &[escape::granted(escape_cost)],
    abilities: &[mana_ability(
        TAP,
        add_by(mana::add_for_each_subtype_you_control::<{ Mana::G as u8 }, { lands::sub(Subtype::Dinosaur) }>),
        "{T}: Add {G} for each Dinosaur you control.",
    )],
    ..oracle::JURASSIC_PARK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            become_walls,
            "I \u{2014} For each opponent, up to one target noncreature artifact they control becomes a 0/4 Wall artifact creature with defender for as long as you control this Saga.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        chapter(2, create_a_hasty_dinosaur, "II \u{2014} Create a 3/3 green Dinosaur creature token with trample. It gains haste until end of turn."),
        chapter(
            3,
            destroy_all_walls_then_return_transformed,
            "III \u{2014} Destroy all Walls. Exile this Saga, then return it to the battlefield transformed under your control.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::WELCOME_TO
};
pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];

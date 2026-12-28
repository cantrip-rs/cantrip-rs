use cantrip_api::*;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// Tiny, the legendary 2/2 green Dog Detective creature token with trample that Sophia makes (CR 111.1, 205.4a).
pub static TINY: CardDef = CardDef {
    name: "Tiny",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Dog, Subtype::Detective]),
    keywords: Keywords::of(&[Keyword::Trample]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// "When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective creature token with trample."
fn make_tiny(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TINY, 1)?;
    Ok(())
}

/// The cost's "an artifact token": an artifact token its controller controls (CR 111.1, 701.21a).
fn artifact_token_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Artifact) && q.obj(id).token && q.controller(id) == asker.controller
}

/// "Create a Food token, then investigate." (CR 111.10b, 701.16a): the Food first, then the Clue.
fn food_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 1)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            make_tiny,
            "When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective creature token with trample.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, artifact_token_you_control)),
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Dog) }>,
            "{1}, Sacrifice an artifact token: Put a +1/+1 counter on each Dog you control.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Dog) }>),
            food_then_investigate,
            "Whenever a Dog you control deals combat damage to a player, create a Food token, then investigate.",
        ),
    ],
    ..oracle::SOPHIA_DOGGED_DETECTIVE
};

pub static EXTRA: &[&CardDef] = &[&TINY, &tokens::FOOD, &tokens::CLUE];

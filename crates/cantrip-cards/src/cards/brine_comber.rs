use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ENTERS_OR_TARGETED: EventMask = EventMask(EventMask::ZONE_CHANGE.0 | EventMask::BECAME_TARGET.0);

/// "[`permanent`] becomes the target of an Aura spell" (CR 115.10, 303.4a): a spell, not an ability of an Aura, whoever casts it.
/// The Aura word is one of `source`'s text (CR 612).
fn becomes_the_target_of_an_aura_spell(q: &dyn Query, source: ObjectId, permanent: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(target), by, ability: false, .. }
            if *target == permanent && q.chars(*by).has_subtype(q.words(source).subtype(Subtype::Aura)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever this creature enters or becomes the target of an Aura spell" (CR 603.2, 603.6a): one ability with two events.
fn this_enters_or_is_targeted_by_an_aura_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, source, event).or_else(|| becomes_the_target_of_an_aura_spell(q, source, source, event))
}

/// "Whenever this Aura enters or enchanted creature becomes the target of an Aura spell" (CR 603.2, 603.6a): the creature this
/// Aura is attached to then. The spell this Aura was is no longer a spell once it enchants anything.
fn this_enters_or_enchanted_creature_is_targeted_by_an_aura_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, source, event)
        .or_else(|| becomes_the_target_of_an_aura_spell(q, source, q.obj(source).attached_to?, event))
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(ENTERS_OR_TARGETED, this_enters_or_enchanted_creature_is_targeted_by_an_aura_spell),
        tokens::create_a_white_flying_spirit,
        "Whenever this Aura enters or enchanted creature becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying.",
    )],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::BRINEBOUND_GIFT
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(ENTERS_OR_TARGETED, this_enters_or_is_targeted_by_an_aura_spell),
        tokens::create_a_white_flying_spirit,
        "Whenever this creature enters or becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying.",
    )],
    ways: &[disturb::way(cost("{W}{U}"), "Disturb {W}{U}")],
    back: Some(&BACK),
    ..oracle::BRINE_COMBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];

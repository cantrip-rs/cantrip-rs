use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Up to one target card of the other type from your graveyard" (CR 115.1): the other of instant and sorcery to the instant or
/// sorcery spell that triggered the ability, which is its subject (`event_subject`). A card in your graveyard, not a copy or a token.
fn other_type_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(spell) = q.event_subject() else { return false };
    let other = if q.chars(spell).is(CardType::Instant) { CardType::Sorcery } else { CardType::Instant };
    targets::card_in_your_graveyard(q, asker, t, &[other])
}

/// "Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card of the other type from your
/// graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead." The target is
/// chosen as the trigger goes on the stack; if it is still a legal target as the trigger resolves, the ability's controller may cast
/// it during resolution (CR 608.2g), and a spell cast this way is exiled instead of going to the graveyard (CR 614.1a).
fn cast_the_target_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::Cast,
        &[card],
        1,
        CastTerms { exile_instead: ExileInstead::Spell, ..CastTerms::default() },
        |_, _, _| true,
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
        cast_the_target_from_your_graveyard,
        "Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead.",
    )
    .targets(&[up_to_one(other_type_card_in_your_graveyard)])],
    ..oracle::GALE_WATERDEEP_PRODIGY
};

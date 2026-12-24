use cantrip_api::*;
use cantrip_mechanics::{afflict, choose, triggers};
use cantrip_oracle as oracle;

/// "You may cast an instant or sorcery spell from your hand without paying its mana cost" (CR 118.9, 601.2b): offered when the
/// creature attacks and isn't blocked; the card stays in hand when the player declines.
fn may_cast_an_instant_or_sorcery_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    choose::may_cast_from_hand_free(g, you, item.object, "instant or sorcery spell", |g, card, way| {
        let c = g.chars_as_cast(card, way.way, you);
        c.is(CardType::Instant) || c.is(CardType::Sorcery)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<4>("Afflict 4 (Whenever this creature becomes blocked, defending player loses 4 life.)"),
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            may_cast_an_instant_or_sorcery_free,
            "Whenever this creature attacks and isn't blocked, you may cast an instant or sorcery spell from your hand without paying its mana cost.",
        ),
    ],
    ..oracle::WILDFIRE_ETERNAL
};

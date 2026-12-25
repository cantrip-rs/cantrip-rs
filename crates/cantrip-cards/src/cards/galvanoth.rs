use cantrip_api::*;
use cantrip_mechanics::{choose, effects, top_of_library, triggers};
use cantrip_oracle as oracle;

const LOOK_AT_TOP: Question = Question::new(
    "Look", "look at the top card of your library?", "If you don't, nothing is cast", "Look at it", "Don't look",
);

/// "At the beginning of your upkeep, you may look at the top card of your library. You may cast it without paying its mana cost
/// if it's an instant or sorcery spell." (CR 603.2, 118.9, 608.2g). The card is looked at only if the controller chooses, and it
/// stays on top of the library unless it is cast: a card that is not an instant or sorcery is not offered, so it is not cast
/// and not revealed (the ruling). The cast is for nothing, as the spell's face is judged (CR 601.3e, 709.3a), and it goes to the
/// stack as the trigger resolves (`choose::cast_up_to_among`).
fn look_at_top_may_cast_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&LOOK_AT_TOP))? {
        return Ok(());
    }
    g.look_at(you, &[top]);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &[top], 1, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        look_at_top_may_cast_instant_or_sorcery,
        "At the beginning of your upkeep, you may look at the top card of your library. You may cast it without paying its mana cost if it's an instant or sorcery spell.",
    )],
    ..oracle::GALVANOTH
};

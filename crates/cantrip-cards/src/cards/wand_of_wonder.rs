use cantrip_api::*;
use cantrip_mechanics::{choose, library};
use cantrip_oracle as oracle;

/// "Roll a d20. Each opponent exiles cards from the top of their library until they exile an instant or sorcery card, then shuffles the
/// rest into their library. You may cast up to X instant and/or sorcery spells from among cards exiled this way without paying their
/// mana costs. 1—9 | X is one. 10—19 | X is two. 20 | X is three." (CR 706.3, 101.4, 608.2g, 118.9): an opponent with no such card
/// exiles the whole library and shuffles it back in.
fn wonder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = match g.roll_die(you, 20).result {
        1..=9 => 1,
        10..=19 => 2,
        20 => 3,
        _ => 0,
    };
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != you).collect();
    let mut found = Vec::new();
    for opponent in opponents {
        let (mut exiled, hit) = library::exile_until(g, opponent, None, &library::instant_or_sorcery_card);
        exiled.retain(|&card| Some(card) != hit);
        if exiled.is_empty() {
            g.shuffle(opponent);
        } else {
            g.put_into_library(&exiled, LibraryPlace::ShuffledIn);
        }
        found.extend(hit);
    }
    let free = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &found, x, free, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        wonder,
        "{4}, {T}: Roll a d20. Each opponent exiles cards from the top of their library until they exile an instant or sorcery card, then shuffles the rest into their library. You may cast up to X instant and/or sorcery spells from among cards exiled this way without paying their mana costs.\n1\u{2014}9 | X is one.\n10\u{2014}19 | X is two.\n20 | X is three.",
    )],
    ..oracle::WAND_OF_WONDER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost."
/// (CR 701.13a, 608.2g): cast as the ability resolves or not at all; a library with no nonland card exiles all of it.
fn exile_until_a_nonland_card_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = library::exile_until_any_nonland(g, item.controller, None) {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_from_outside_your_hand),
            effects::damage_each_opponent_n::<2>,
            "Whenever you cast a spell from anywhere other than your hand, Nico Minoru deals 2 damage to each opponent.",
        ),
        ability(
            cost("{2}{R}").and(TAP).and(discard_cards(1)),
            exile_until_a_nonland_card_and_may_cast_it,
            "{2}{R}, {T}, Discard a card: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost.",
        ),
    ],
    ..oracle::NICO_MINORU_RUNAWAY
};

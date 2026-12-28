use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets, tokens, weaken_attackers};
use cantrip_oracle as oracle;

/// I: "Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn." The
/// delayed ability watches until the controller's next turn begins (CR 603.7b, 611.2), `weaken_attackers` being the shared body.
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    weaken_attackers::until_your_next_turn(g, item, &CARD);
    Ok(())
}

/// II: "Discard any number of cards, then investigate twice for each card discarded this way." The player chooses any number of
/// cards of their hand (none included; nothing is asked of an empty hand, CR 608.2d), they are discarded together (CR 701.9a),
/// then the Saga's controller investigates twice for each card that was discarded (CR 701.16a). Nothing is investigated for no
/// cards. The number is the cards discarded, as `effects::discard_any_number_then_draw` counts them.
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::any_number_of(g, you, item.object, Purpose::Discard, "", hand.clone(), hand)?;
    if chosen.is_empty() {
        return Ok(());
    }
    let discarded = g.discard_together(&chosen);
    for _ in 0..discarded.len() * 2 {
        tokens::investigate(g, you)?;
    }
    Ok(())
}

/// III: the targets still in the graveyard go in and the library is shuffled (CR 701.24a). The text has no "may", so the library is
/// shuffled with no target chosen too.
pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn."),
        chapter(2, chapter_two, "II \u{2014} Discard any number of cards, then investigate twice for each card discarded this way."),
        chapter(3, library::shuffle_chosen_targets_into_your_library, "III \u{2014} Shuffle up to three target cards from your graveyard into your library.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD.between(0, 3)]),
    ],
    delayed: &[weaken_attackers::delayed_ability::<2>("Whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn.")],
    ..oracle::TAMIYO_MEETS_THE_STORY_CIRCLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

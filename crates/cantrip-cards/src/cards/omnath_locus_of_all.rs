use cantrip_api::*;
use cantrip_mechanics::{effects, mana, top_of_library, triggers};
use cantrip_oracle as oracle;

static REVEAL: Question = Question::new(
    "RevealForMana",
    "reveal it and add three mana?",
    "Only if it has three or more colored mana symbols in its mana cost. It goes to your hand either way",
    "Reveal it",
    "Don't reveal it",
);

/// "If you would lose unspent mana, that mana becomes black instead." (CR 106.4, 614.1a): the controller's mana only; "black" is read
/// through Omnath's words (CR 612.2).
fn your_unspent_mana_becomes_black(q: &dyn Query, asker: &Asker, player: PlayerId) -> Option<Mana> {
    (player == asker.controller).then(|| q.words(asker.source).color(Color::Black).mana())
}

/// "Look at the top card of your library. You may reveal that card if it has three or more colored mana symbols in its mana cost. If you
/// do, add three mana in any combination of its colors and put it into your hand. If you don't reveal it, put it into your hand." (CR
/// 107.4, 701.20.) Whether to reveal it is asked whatever the card is, so the question tells the other players nothing of it (CR 400.2); a
/// yes to one with fewer symbols is a no. A hybrid or Phyrexian symbol is one symbol of its colors (CR 107.4e-f).
fn look_at_the_top_card_and_take_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    if effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? && g.mana_cost(top).symbols_among(ColorSet(0b11111)) >= 3 {
        g.reveal(you, &[top]);
        let colors = g.chars(top).colors;
        if !colors.is_empty() {
            let asker = g.item_asker(item, you);
            mana::add_in_any_combination(g, &asker, colors, 3)?;
        }
        g.return_to_hand_revealed(&[top]);
    } else {
        g.return_to_hand(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    mana_lost_becomes: &[your_unspent_mana_becomes_black],
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        look_at_the_top_card_and_take_it,
        "At the beginning of your first main phase, look at the top card of your library. You may reveal that card if it has three or more colored mana symbols in its mana cost. If you do, add three mana in any combination of its colors and put it into your hand. If you don't reveal it, put it into your hand.",
    )
    .produces_mana()],
    ..oracle::OMNATH_LOCUS_OF_ALL
};

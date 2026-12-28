use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "III — Shuffle any number of target cards from your graveyard into your library. Add {U}{U}." (CR 608.2b-c, 701.24a, 701.24d): the
/// library is shuffled even with no card to go in. With every chosen target illegal the ability does not resolve, so no mana is added.
/// It targets, so it is no mana ability (CR 605.1b).
fn shuffle_in_and_add_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::shuffle_chosen_targets_into_your_library(g, item)?;
    g.end_sentence();
    g.add_mana(item.controller, Mana::U, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::draw_then_discard::<2, 1>, "I \u{2014} Draw two cards, then discard a card."),
        chapter(2, effects::draw_then_discard::<2, 1>, "II \u{2014} Draw two cards, then discard a card."),
        chapter(3, shuffle_in_and_add_mana, "III \u{2014} Shuffle any number of target cards from your graveyard into your library. Add {U}{U}.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CARD_IN_YOUR_GRAVEYARD }
                .labelled("Cards to shuffle into your library")]),
    ],
    ..oracle::THE_BATH_SONG
};

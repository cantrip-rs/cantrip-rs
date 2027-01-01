use cantrip_api::*;
use cantrip_mechanics::{choose, creature_cards_in_graveyard, library, select, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library, where X is the number of creature cards in your graveyard. You may put a green
/// permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library
/// in a random order." (CR 701.20a, 202.3e, 608.2h): X is counted as the ability resolves; "green" is a word of this text
/// (CR 612.2). A card that can't enter (a creature card under Grafdigger's Cage) is no option to choose (CR 608.2d, `choose::select`), and with no
/// option among cards every player sees nobody is asked.
fn undergrowth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = creature_cards_in_graveyard(g, you);
    let revealed = top_of_library(g, you, x);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let green = g.words(item.object).color(Color::Green);
    let eligible: Vec<ObjectId> = revealed
        .iter()
        .copied()
        .filter(|&card| {
            let chars = g.chars(card);
            targets::is_permanent_card(&chars) && chars.colors.has(green) && g.mana_value(card) <= x as u32
        })
        .collect();
    if !eligible.is_empty() {
        let rule = Selection::listed(select::up_to(1), &revealed, eligible).called("green permanent card with mana value X or less");
        for card in choose::select(g, you, item.object, Purpose::PutOntoBattlefield, revealed.clone(), rule)? {
            g.put_onto_battlefield(card, you, false)?;
        }
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        undergrowth,
        "Undergrowth \u{2014} When you cast this spell, reveal the top X cards of your library, where X is the number of creature cards in your graveyard. You may put a green permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::HATCHERY_SPIDER
};

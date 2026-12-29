use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, tokens};
use cantrip_oracle as oracle;

fn discard_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_then_draw(g, item, 1)
}

/// "Reveal up to five nonland cards from your hand. For each of those cards that has the same mana value as another card revealed this
/// way, create a Treasure token." (CR 701.20a, 202.3): every card of a pair, three of a kind and so on counts, each once; the
/// Treasures are made together.
fn reveal_and_create_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.hand_of(you).to_vec();
    let rule = select::Selection::of(select::up_to(5), &[select::NONLAND]).called("nonland");
    let revealed = choose::select(g, you, item.object, Purpose::Reveal, hand, rule)?;
    g.reveal(you, &revealed);
    let values: Vec<u32> = revealed.iter().map(|&card| g.mana_value(card)).collect();
    let matching = values.iter().filter(|value| values.iter().filter(|other| other == value).count() > 1).count();
    tokens::create_by_rule(g, you, &tokens::TREASURE, matching as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, discard_then_draw, "I \u{2014} Discard a card, then draw a card."),
        chapter(2, discard_then_draw, "II \u{2014} Discard a card, then draw a card."),
        chapter(3, reveal_and_create_treasures, "III \u{2014} Reveal up to five nonland cards from your hand. For each of those cards that has the same mana value as another card revealed this way, create a Treasure token."),
    ],
    ..oracle::VAULT_21_HOUSE_GAMBIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

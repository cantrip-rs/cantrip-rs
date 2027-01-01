use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// Undergrowth: "When Izoni enters, create a 1/1 black and green Insect creature token for each creature card in your
/// graveyard." (CR 608.2h): counted as the ability resolves.
fn insects_for_creature_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creature_cards_in_graveyard(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::INSECT_BLACK_GREEN, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            insects_for_creature_cards,
            "Undergrowth \u{2014} When Izoni enters, create a 1/1 black and green Insect creature token for each creature card in your graveyard.",
        ),
        ability(
            cost("{B}{G}").and(sacrifice(1, targets::filters::another_creature)),
            effects::gain_life_then_draw::<1, 1>,
            "{B}{G}, Sacrifice another creature: You gain 1 life and draw a card.",
        ),
    ],
    ..oracle::IZONI_THOUSAND_EYED
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_BLACK_GREEN];

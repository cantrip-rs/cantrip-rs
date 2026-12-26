use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const MENACE: u128 = Keywords::of(&[Keyword::Menace]).0;

/// "For each creature card in your graveyard, put a +1/+1 counter on each creature you control" (CR 122.1a, 608.2h): as many
/// counters on each as there are creature cards in the graveyard as the ability resolves.
fn counters_for_each_creature_card_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = g.state().graveyard_cards(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as i32;
    effects::counters_on_creatures_you_control(g, you, CounterKind::PlusOne, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, MENACE>,
            "+2: Put a +1/+1 counter on up to one target creature. That creature gains menace until end of turn.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-10),
            counters_for_each_creature_card_in_graveyard,
            "\u{2212}10: For each creature card in your graveyard, put a +1/+1 counter on each creature you control.",
        ),
    ],
    ..oracle::VRASKA_REGAL_GORGON
};

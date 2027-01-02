use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 black and green Pest creature token with 'When this token dies, you gain 1 life.'" (CR 111.1)
fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEST, 1)?;
    Ok(())
}

/// "Each opponent mills cards equal to the amount of life you gained this turn." (CR 701.17, 101.4): the life gained, not
/// net of any lost (its ruling), read once as the ability resolves.
fn opponents_mill_life_gained(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gained = g.history().life_gained(item.controller);
    effects::each_opponent_of_mills(g, item.controller, gained);
    Ok(())
}

/// "Exile four target cards from a single graveyard. Draw a card." (CR 608.2b): the targets still legal are exiled.
fn exile_the_four_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_targets(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

fn creature_land_or_planeswalker_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature, CardType::Land, CardType::Planeswalker])
}

/// "Return up to two target creature, land, and/or planeswalker cards from your graveyard to your hand. Each player gains 4
/// life. Exile Restorative Burst." (CR 119.3, 101.4, 608.2c): with no target chosen the rest still happens, and with every
/// chosen target illegal the spell doesn't resolve (CR 608.2b).
fn restorative_burst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    g.end_sentence();
    let gains: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: 4 }).collect();
    g.together(&gains);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

/// Restorative Burst, the back face.
pub static BACK: CardDef = CardDef {
    spell: spell(&[up_to(2, creature_land_or_planeswalker_card_in_your_graveyard)], restorative_burst),
    ..oracle::RESTORATIVE_BURST
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{T}").and(discard_cards(1)),
            create_a_pest,
            "{T}, Discard a card: Create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
        ),
        ability(
            cost("{1}, {T}"),
            opponents_mill_life_gained,
            "{1}, {T}: Each opponent mills cards equal to the amount of life you gained this turn.",
        ),
        ability(cost("{4}, {T}"), exile_the_four_and_draw, "{4}, {T}: Exile four target cards from a single graveyard. Draw a card.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD.between(4, 4).together(targets::IN_A_SINGLE_GRAVEYARD)]),
    ],
    back: Some(&BACK),
    ..oracle::PESTILENT_CAULDRON
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];

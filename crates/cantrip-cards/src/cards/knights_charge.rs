use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Return all Knight creature cards from your graveyard to the battlefield." (CR 400.7, 110.2a): every Knight creature card in your
/// graveyard as this resolves enters together, under your control. "Knight" is read through the card's text (CR 612).
fn return_all_knight_creature_cards_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let knight = g.words(item.object).subtype(Subtype::Knight);
    let knights: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).has_subtype(knight))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&knights)?;
    Ok(())
}

/// "Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life" (CR 508.1m, 603.2): each attacking Knight
/// of its controller's triggers once, and the drain of CR 119.3 is one loss and one gain.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Knight) }>),
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life.",
        ),
        ability(
            cost("{6}{W}{B}").and(SACRIFICE_THIS),
            return_all_knight_creature_cards_from_your_graveyard,
            "{6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from your graveyard to the battlefield.",
        ),
    ],
    ..oracle::KNIGHTS_CHARGE
};

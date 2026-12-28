use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Choose a card at random in your graveyard. If it's a creature card, put it onto the battlefield. Otherwise, put it into your
/// hand." (CR 701.9b, 608.2d): not a target, chosen as the ability resolves from the graveyard as it is then (the rulings).
fn choose_a_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let Some(card) = library::random_of(g, &graveyard) else { return Ok(()) };
    if g.chars(card).is(CardType::Creature) {
        g.put_onto_battlefield(card, you, false)?;
    } else {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<10>, "When this enchantment enters, mill ten cards."),
        triggered(
            triggers::YOUR_UPKEEP,
            choose_a_card_at_random,
            "At the beginning of your upkeep, choose a card at random in your graveyard. If it's a creature card, put it onto the battlefield. Otherwise, put it into your hand.",
        ),
    ],
    ..oracle::DEADBRIDGE_CHANT
};

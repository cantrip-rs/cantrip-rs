use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile up to two target cards from graveyards. For each creature card exiled this way, you gain 1 life." (CR 608.2b, 119.3): the
/// targets still in their graveyards are exiled together, and the life, one gain, counts the creature cards among those exiled.
fn exile_and_gain_life_per_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    g.end_sentence();
    let creatures = exiled.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).count();
    g.gain_life(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // A Saga's lore counters, its chapter triggers and its sacrifice after the final chapter are the core's (CR 715).
    abilities: &[
        chapter(1, effects::each_player_mills::<3>, "I \u{2014} Each player mills three cards."),
        chapter(
            2,
            exile_and_gain_life_per_creature,
            "II \u{2014} Exile up to two target cards from graveyards. For each creature card exiled this way, you gain 1 life.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD.between(0, 2)]),
        chapter(
            3,
            effects::return_first_target_to_hand,
            "III \u{2014} Return target creature or land card from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_OR_LAND_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::THE_BINDING_OF_THE_TITANS
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::lands;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_oracle as oracle;

/// "Return all Knight creature cards from your graveyard to the battlefield." (CR 400.7, 110.2a): every creature card with the
/// Knight type, read through this card's words (CR 612.2), in its controller's graveyard as this resolves, entering together.
fn return_the_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let knight = g.words(item.object).subtype(Subtype::Knight);
    let you = item.controller;
    let knights: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).has_subtype(knight))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&knights)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Once for each attacking Knight (CR 508.1m, 603.2).
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Knight) }>),
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life.",
        ),
        ability(
            cost("{6}{W}{B}").and(SACRIFICE_THIS),
            return_the_knights,
            "{6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from your graveyard to the battlefield.",
        ),
    ],
    ..oracle::KNIGHTS_CHARGE
};

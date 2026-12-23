use cantrip_api::*;
use cantrip_mechanics::{choose, effects, graveyards, select, targets::filters, triggers};
use cantrip_oracle as oracle;

/// "You may put a land card from a graveyard onto the battlefield tapped under your control" (CR 608.2d, 110.2a): a land card of any
/// player's graveyard, chosen as the ability resolves, or none.
fn may_put_a_land_card_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = graveyards::cards_in_graveyards(g.state()).collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::land_cards(select::up_to(1)))?;
    if let Some(&land) = chosen.first() {
        g.put_onto_battlefield(land, you, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            may_put_a_land_card_onto_the_battlefield_tapped,
            "Whenever Soul of Windgrace enters or attacks, you may put a land card from a graveyard onto the battlefield tapped under your control.",
        ),
        ability(cost("{G}").and(discard(1, filters::land)), effects::gain_life_amount::<3>, "{G}, Discard a land card: You gain 3 life."),
        ability(cost("{1}{R}").and(discard(1, filters::land)), |g, item| effects::draw(g, item, 1), "{1}{R}, Discard a land card: Draw a card."),
        ability(
            cost("{2}{B}").and(discard(1, filters::land)),
            effects::this_gains_indestructible_then_tap,
            "{2}{B}, Discard a land card: Soul of Windgrace gains indestructible until end of turn. Tap it.",
        ),
    ],
    ..oracle::SOUL_OF_WINDGRACE
};

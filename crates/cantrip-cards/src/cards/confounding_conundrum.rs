use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::triggers::{AN_OPPONENTS_SECOND_LAND_ENTERS, THIS_ENTERS};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "A land they control", chosen on resolution (CR 608.2d), tapped or untapped, the one that just entered among them.
const LAND: Selection = Selection::of(as_many_as_can(1), &[select::LAND]).called("land");

/// "They return a land they control to its owner's hand": that opponent chooses.
fn they_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, LAND)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card."),
        triggered(
            AN_OPPONENTS_SECOND_LAND_ENTERS,
            they_return_a_land,
            "Whenever a land an opponent controls enters, if that player had another land enter the battlefield under their control this turn, they return a land they control to its owner's hand.",
        ),
    ],
    ..oracle::CONFOUNDING_CONUNDRUM
};

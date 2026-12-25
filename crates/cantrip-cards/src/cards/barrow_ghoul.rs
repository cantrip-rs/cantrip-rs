use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, triggers};
use cantrip_oracle as oracle;

const EXILE_TOP_CREATURE: Question = Question::new(
    "Exile", "exile the top creature card of your graveyard?", "If you don't, sacrifice this creature", "Exile it", "Don't exile",
);

/// "At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard." (CR 608.2,
/// 701.13a, 701.21a): the top card of a graveyard is the one put there most recently, the last of the zone. With no creature card
/// there the controller cannot exile one (CR 608.2d), so they are not asked and the creature is sacrificed; otherwise they choose,
/// and a decline sacrifices it.
fn sacrifice_creature_unless_exile_top_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let controller = item.controller;
    let top = graveyards::top_creature_card(g, controller);
    let exiled = match top {
        Some(card) => {
            let chose = effects::ask_may(g, controller, item.object, Purpose::Ask(&EXILE_TOP_CREATURE))?;
            if chose {
                g.exile(card);
            }
            chose
        }
        None => false,
    };
    if !exiled {
        g.sacrifice(controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_exile_top_creature_card,
            "At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard.",
        ),
    ],
    // "The top creature card of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::BARROW_GHOUL
};

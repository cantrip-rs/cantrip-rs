use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "That creature's controller may search their library for a creature card, put that card onto the battlefield, then shuffle."
/// (CR 608.2h, 701.23): the player who controlled the creature as it last existed, not this Aura's controller.
fn its_controller_may_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    library::player_may_search_for_a_creature_onto_the_battlefield(g, controller, item.object)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        its_controller_may_search,
        "When enchanted creature dies, that creature's controller may search their library for a creature card, put that card onto the battlefield, then shuffle.",
    )],
    ..oracle::PATTERN_OF_REBIRTH
};

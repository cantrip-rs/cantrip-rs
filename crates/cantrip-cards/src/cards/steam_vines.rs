use cantrip_api::*;
use cantrip_mechanics::{attach, effects, select, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's controller. That player attaches
/// this Aura to a land of their choice" (CR 608.2, 701.8a, 120.3, 701.3a): the destruction and the damage are one sentence,
/// and the controller of the land (as it was) chooses one land this Aura may enchant; with none, it goes to the graveyard (CR 704.5m).
fn destroy_it_and_deal_one_then_attach_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(land);
    g.destroy(land);
    effects::ping_subject_controller::<1>(g, item)?;
    g.end_sentence();
    attach::attach_to_a_land_of_their_choice(g, item, controller, select::exactly(1))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(
        ATTACHED_PERMANENT_BECOMES_TAPPED,
        destroy_it_and_deal_one_then_attach_aura,
        "When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's controller. That player attaches this Aura to a land of their choice.",
    )],
    ..oracle::STEAM_VINES
};

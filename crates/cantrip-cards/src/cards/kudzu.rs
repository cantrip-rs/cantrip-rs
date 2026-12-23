use cantrip_api::*;
use cantrip_mechanics::{attach, select, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "When enchanted land becomes tapped, destroy it. That land's controller may attach this Aura to a land of their choice." (CR 608.2, 701.8a, 701.3a).
fn destroy_lands_controller_attach_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = item.subject.object() else { return Ok(()) };
    g.destroy(land);
    g.end_sentence();
    let controller = g.controller(land);
    attach::attach_to_a_land_of_their_choice(g, item, controller, select::up_to(1))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_PERMANENT_BECOMES_TAPPED,
            destroy_lands_controller_attach_aura,
            "When enchanted land becomes tapped, destroy it. That land's controller may attach this Aura to a land of their choice.",
        ),
    ],
    enchant: Some(targets::LAND),
    ..oracle::KUDZU
};

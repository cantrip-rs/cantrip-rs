use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, players, targets};
use cantrip_oracle as oracle;

/// "This Aura's controller sacrifices it, then draws two cards." (CR 701.21a, 121.1): the player who controls the Aura as the ability
/// resolves, or who last controlled it if it has left (CR 608.2h) - never the opponent who activated the ability. They draw though there
/// is no Aura left to sacrifice.
fn sacrifice_it_then_its_controller_draws_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let controller = g.controller(item.object);
    g.sacrifice(controller, &[item.object]);
    g.end_sentence();
    g.draw(controller, 2);
    Ok(())
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached. "Discard two cards: ..." (CR 602.2, 701.9): the activated ability's cost is discarding two cards.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        discard_cards(2),
        sacrifice_it_then_its_controller_draws_two,
        "Discard two cards: This Aura's controller sacrifices it, then draws two cards. Only your opponents may activate this ability.",
    )
    .activated_by(players::only_your_opponents)],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::SOUL_RANSOM
};

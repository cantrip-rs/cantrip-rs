use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield tapped and attacking" (CR 110.2a, 508.4): the card
/// enters attacking what its controller chooses (`combat::choose_attack_target`), without having been declared as an attacker,
/// so "whenever attacks" abilities do not see it. With nothing to attack (`Target::None`) it only enters tapped (CR 508.4a).
fn return_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let defender = combat::choose_attack_target(g, item.controller, item.object)?.unwrap_or(Target::None);
    g.put_onto_battlefield_attacking(card, item.controller, defender, &[]).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        return_tapped_and_attacking,
        "Whenever this creature attacks, return target creature card from your graveyard to the battlefield tapped and attacking.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::YORE_TILLER_NEPHILIM
};

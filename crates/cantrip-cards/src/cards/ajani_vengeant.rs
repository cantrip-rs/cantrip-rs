use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Ajani Vengeant deals 3 damage to any target and you gain 3 life." (CR 608.2c).
fn helix(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 3, 3)
}

/// "Destroy all lands target player controls." (CR 701.8a): the lands they control as it resolves, together.
fn destroy_their_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::target_doesnt_untap_during_its_controllers_next_untap_step,
            "+1: Target permanent doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::PERMANENT]),
        ability(loyalty(-2), helix, "\u{2212}2: Ajani Vengeant deals 3 damage to any target and you gain 3 life.").targets(&[targets::ANY]),
        ability(loyalty(-7), destroy_their_lands, "\u{2212}7: Destroy all lands target player controls.").targets(&[targets::PLAYER]),
    ],
    ..oracle::AJANI_VENGEANT
};

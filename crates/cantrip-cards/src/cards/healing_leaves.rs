use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn" (CR 615.7): a shield of 3 on the creature,
/// player, planeswalker or battle, used up 1 for each 1 damage it prevents, from any source, until end of turn.
fn shields_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::target_player_gains::<3>, "Target player gains 3 life.").targets(&[targets::PLAYER]),
    mode(shields_three, "Prevent the next 3 damage that would be dealt to any target this turn.").targets(&[targets::ANY]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to any target this turn.")],
    ..oracle::HEALING_LEAVES
};

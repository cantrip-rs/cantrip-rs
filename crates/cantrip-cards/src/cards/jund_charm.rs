use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Jund Charm deals 2 damage to each creature." (CR 120.3)
fn two_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 2);
    Ok(())
}

/// "Choose one" (CR 700.2): the mode and its target are chosen as the spell is cast.
static MODAL: ModalDef = modes(&[
    mode(effects::exile_target_players_graveyards, "Exile target player's graveyard.").targets(&[targets::PLAYER]),
    mode(two_to_each_creature, "Jund Charm deals 2 damage to each creature."),
    mode(effects::two_plus_one_counters_on_target, "Put two +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::JUND_CHARM };

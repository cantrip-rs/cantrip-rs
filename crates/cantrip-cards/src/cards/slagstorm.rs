use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Slagstorm deals 3 damage to each creature."
fn creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 3);
    Ok(())
}

/// Choose one (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(creatures, "Slagstorm deals 3 damage to each creature."),
    mode(effects::damage_each_player_n::<3>, "Slagstorm deals 3 damage to each player."),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SLAGSTORM };

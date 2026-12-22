use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Famine deals 3 damage to each creature and each player." (CR 120.2).
fn famine_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_player_n(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], famine_damage),
    ..oracle::FAMINE
};

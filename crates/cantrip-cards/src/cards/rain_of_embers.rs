use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Rain of Embers deals 1 damage to each creature and each player." (CR 120.2).
fn rain_of_embers_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_player_n(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], rain_of_embers_damage),
    ..oracle::RAIN_OF_EMBERS
};

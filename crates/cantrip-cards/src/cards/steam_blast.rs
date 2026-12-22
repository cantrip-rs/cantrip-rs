use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Steam Blast deals 2 damage to each creature and each player." (CR 120.2).
fn steam_blast_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_player_n(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], steam_blast_damage),
    ..oracle::STEAM_BLAST
};

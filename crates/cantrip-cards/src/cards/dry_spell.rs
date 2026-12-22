use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Dry Spell deals 1 damage to each creature and each player." (CR 120.2).
fn dry_spell_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_player_n(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], dry_spell_damage),
    ..oracle::DRY_SPELL
};

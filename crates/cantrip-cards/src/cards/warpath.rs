use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Warpath deals 3 damage to each blocking creature and each blocked creature." (CR 120.3, 509.1g, 509.1h): an attacker stays blocked
/// when its blockers have left combat, and the damage is dealt together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature_where(g, item, 3, |g, id| g.is_blocking(id) || g.is_blocked(id));
        Ok(())
    }),
    ..oracle::WARPATH
};

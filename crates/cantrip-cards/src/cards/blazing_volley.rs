use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Blazing Volley deals 1 damage to each creature your opponents control." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature_opponents_control(g, item, 1);
        Ok(())
    }),
    ..oracle::BLAZING_VOLLEY
};

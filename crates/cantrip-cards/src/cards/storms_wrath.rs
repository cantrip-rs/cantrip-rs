use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Storm's Wrath deals 4 damage to each creature and each planeswalker." (CR 120.3, 306.8)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature_and_planeswalker(g, item, 4);
        Ok(())
    }),
    ..oracle::STORMS_WRATH
};

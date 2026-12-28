use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may play up to three additional lands this turn." (CR 305.2)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        g.additional_land_plays(item, 3);
        Ok(())
    }),
    ..oracle::SUMMER_BLOOM
};

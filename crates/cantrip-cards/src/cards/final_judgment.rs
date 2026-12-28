use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all creatures." (CR 406.2)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, _| {
        effects::exile_all_creatures(g);
        Ok(())
    }),
    ..oracle::FINAL_JUDGMENT
};

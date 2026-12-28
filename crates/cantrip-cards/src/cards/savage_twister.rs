use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Savage Twister deals X damage to each creature" (CR 120.3): X is announced as the spell is cast (CR 601.2b) and is the same
/// for every creature. The spell has no targets, so it always resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature(g, item, item.x);
        Ok(())
    }),
    ..oracle::SAVAGE_TWISTER
};

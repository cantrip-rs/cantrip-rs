use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player draws X cards." Every player, including the caster, draws X cards (X is chosen on cast).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::each_player_draws_that_many(g, item.x);
        Ok(())
    }),
    ..oracle::PROSPERITY
};

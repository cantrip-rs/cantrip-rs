use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whipflare deals 2 damage to each nonartifact creature" (CR 120.3). Every nonartifact creature is dealt the damage, on either
/// side: the card names no controller.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature_where(g, item, 2, |g, id| !g.chars(id).types.has(CardType::Artifact));
        Ok(())
    }),
    ..oracle::WHIPFLARE
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Shadowstorm deals 2 damage to each creature with shadow" (CR 120.3). Each creature is checked for shadow as the spell
/// resolves, so a creature that gains or loses shadow in the meantime is hit or spared accordingly.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::damage_each_creature_where(g, item, 2, |g, id| g.chars(id).keywords.has(Keyword::Shadow));
        Ok(())
    }),
    ..oracle::SHADOWSTORM
};

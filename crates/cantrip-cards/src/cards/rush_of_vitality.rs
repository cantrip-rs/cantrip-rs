use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains lifelink and indestructible until end of turn." (CR 611.2a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| {
        effects::target_creature_gets_and_gains_all(g, item, 1, 0, &[Keyword::Lifelink, Keyword::Indestructible])
    }),
    ..oracle::RUSH_OF_VITALITY
};

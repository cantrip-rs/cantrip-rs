use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}, {T}"), |g, item| effects::draw(g, item, 4), "{8}, {T}: Draw four cards.")],
    ..oracle::TOWER_OF_FORTUNES
};

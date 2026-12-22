use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{S}"), regenerate::this_effect, "{S}: Regenerate this creature.")],
    ..oracle::RIMEBOUND_DEAD
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W/P}"), effects::transform_self, "{3}{W/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    ..oracle::HARRIED_ARTISAN
};

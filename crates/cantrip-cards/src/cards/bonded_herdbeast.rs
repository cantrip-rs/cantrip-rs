use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{R/P}"), effects::transform_self, "{4}{R/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    ..oracle::BONDED_HERDBEAST
};

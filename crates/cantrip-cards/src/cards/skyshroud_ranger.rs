use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::may_put_a_land_from_hand,
        "{T}: You may put a land card from your hand onto the battlefield. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::SKYSHROUD_RANGER
};

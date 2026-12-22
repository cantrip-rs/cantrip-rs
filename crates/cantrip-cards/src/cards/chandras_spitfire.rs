use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::AN_OPPONENT_IS_DEALT_NONCOMBAT_DAMAGE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        AN_OPPONENT_IS_DEALT_NONCOMBAT_DAMAGE,
        effects::pump_self::<3, 0>,
        "Whenever an opponent is dealt noncombat damage, this creature gets +3/+0 until end of turn.",
    )],
    ..oracle::CHANDRAS_SPITFIRE
};

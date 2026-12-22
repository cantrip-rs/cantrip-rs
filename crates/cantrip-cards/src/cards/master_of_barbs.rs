use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::AN_OPPONENT_IS_DEALT_NONCOMBAT_DAMAGE;
use cantrip_oracle as oracle;

/// "Whenever one or more opponents are dealt noncombat damage" (CR 603.2c): damage dealt to several opponents at once is one batch,
/// and the ability, `once_per_batch`, triggers once for it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        AN_OPPONENT_IS_DEALT_NONCOMBAT_DAMAGE,
        effects::creatures_you_control_get::<1, 0>,
        "Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::MASTER_OF_BARBS
};

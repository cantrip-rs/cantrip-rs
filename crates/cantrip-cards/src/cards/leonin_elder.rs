use cantrip_api::*;
use cantrip_mechanics::effects::may_gain_1_life;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You may gain 1 life" (CR 603.2, 119.3): the controller is asked as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_ENTERS,
        may_gain_1_life,
        "Whenever an artifact enters, you may gain 1 life.",
    )],
    ..oracle::LEONIN_ELDER
};

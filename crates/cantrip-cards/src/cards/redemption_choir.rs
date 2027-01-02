use cantrip_api::*;
use cantrip_mechanics::{coven, effects, targets, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_ATTACKS,
        effects::return_first_target_to_battlefield,
        "Coven \u{2014} Whenever this creature enters or attacks, if you control three or more creatures with different powers, return target permanent card with mana value 3 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD_WITH_MANA_VALUE_3_OR_LESS])
    // The coven intervening "if" (CR 603.4, 207.2c): asked as the trigger happens and again as it resolves.
    .condition(coven::you_control_asked)],
    ..oracle::REDEMPTION_CHOIR
};

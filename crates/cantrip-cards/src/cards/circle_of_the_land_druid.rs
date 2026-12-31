use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may mill four cards." (CR 701.17a, 603.6a) and "Natural Recovery — When this creature dies,
/// return target land card from your graveyard to your hand." (CR 700.4, 603.10a). "Natural Recovery" is a flavor word.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::may_mill(g, item, 4),
            "When this creature enters, you may mill four cards. (You may put the top four cards of your library into your graveyard.)",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::return_first_target_to_hand,
            "Natural Recovery \u{2014} When this creature dies, return target land card from your graveyard to your hand.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::CIRCLE_OF_THE_LAND_DRUID
};

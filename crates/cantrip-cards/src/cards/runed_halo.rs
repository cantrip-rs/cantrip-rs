use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

/// "You have protection from the chosen card name" (CR 702.16b, c, e): its controller, not their permanents, can't be targeted,
/// enchanted or dealt damage by anything with the name, their own things included.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::as_this_enters_choose_a_card_name),
    player_protection: &[protection::YOU_HAVE_PROTECTION_FROM_THE_CHOSEN_CARD_NAME],
    ..oracle::RUNED_HALO
};

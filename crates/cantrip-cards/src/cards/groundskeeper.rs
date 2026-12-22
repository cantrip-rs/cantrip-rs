use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target basic land card from your graveyard" (CR 115.1, 205.4a): a land card there with the basic supertype.
fn basic_land_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t) && matches!(t, Target::Object(id) if lands::is_basic_land_card(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), effects::return_first_target_to_hand, "{1}{G}: Return target basic land card from your graveyard to your hand.")
        .targets(&[target(basic_land_card_in_your_graveyard)])],
    ..oracle::GROUNDSKEEPER
};

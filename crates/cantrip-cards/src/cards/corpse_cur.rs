use cantrip_api::*;
use cantrip_mechanics::{effects::may_return_first_target_to_hand, targets::card_in_your_graveyard, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target creature card with infect from your graveyard" (CR 115.1): a creature card in the asker's own graveyard whose
/// characteristics, as the layers make them, include infect.
fn creature_card_with_infect_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.chars(id).has(Keyword::Infect))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, may_return_first_target_to_hand, "When this creature enters, you may return target creature card with infect from your graveyard to your hand.")
            .targets(&[target(creature_card_with_infect_in_your_graveyard)]),
    ],
    ..oracle::CORPSE_CUR
};

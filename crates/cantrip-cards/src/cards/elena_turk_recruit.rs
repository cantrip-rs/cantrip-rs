use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target non-Assassin historic card from your graveyard" (CR 115.1, 700.6): Assassin is a word of this ability's text (CR
/// 612.2), and historic is an artifact, a legendary card or a Saga.
fn non_assassin_historic_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(card) if triggers::is_historic(q, card) && !q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Assassin)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When Elena enters, return target non-Assassin historic card from your graveyard to your hand.",
        )
        .targets(&[target(non_assassin_historic_card_in_your_graveyard)]),
        triggered(
            triggers::HISTORIC_SPELL_YOU_CAST,
            effects::plus_one_counter_on_this,
            "Whenever you cast a historic spell, put a +1/+1 counter on Elena.",
        ),
    ],
    ..oracle::ELENA_TURK_RECRUIT
};

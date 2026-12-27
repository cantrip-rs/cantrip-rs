use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power less than the number of cards in your graveyard" (CR 115.1, 208.1, 608.2b): a creature on the
/// battlefield whose power, as the layers give it, is less than the cards in the caster's graveyard, judged as it is chosen and
/// again as the spell resolves.
fn creature_with_power_less_than_cards_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let cards = q.state().graveyard_cards(asker.controller).count() as i32;
            q.chars(id).power.is_some_and(|power| power < cards)
        })
}

/// "Untap target creature with power less than the number of cards in your graveyard and gain control of it until end of turn. That
/// creature gains haste until end of turn." (CR 608.2c, 613.1b, 611.2a, 702.10): untapped first, while its old controller still controls
/// it. Nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_power_less_than_cards_in_your_graveyard)], effects::untap_gain_control_and_haste_until_end_of_turn),
    ..oracle::TEMPORARY_INSANITY
};

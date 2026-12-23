use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one target permanent card with mana value less than or equal to Carmen's power from your graveyard" (CR 115.1d, 202.3,
/// 208.1): Carmen's power is read as the target is chosen and again as the ability resolves (CR 608.2b), and if Carmen has left,
/// its power is the one it last had on the battlefield (CR 608.2h).
fn permanent_card_in_your_graveyard_up_to_carmens_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    u32::try_from(targets::power_or_last_known(q, asker.source))
        .is_ok_and(|power| targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, power))
}

/// "Whenever a player sacrifices a permanent, put a +1/+1 counter on Carmen and you gain 1 life." (CR 603.2, 701.21a, 122.1, 119.3.)
/// Every player's sacrifice counts, the controller's included, and each permanent sacrificed is its own trigger.
///
/// "Whenever Carmen attacks, return up to one target permanent card ... to the battlefield." (CR 508.1m, 115.1d, 400.7.) Nothing
/// happens if no target was chosen or the card is no longer a legal target when it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::A_PLAYER_SACRIFICES_A_PERMANENT,
            effects::plus_one_counter_on_this_and_gain_a_life,
            "Whenever a player sacrifices a permanent, put a +1/+1 counter on Carmen and you gain 1 life.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            effects::return_first_target_to_battlefield,
            "Whenever Carmen attacks, return up to one target permanent card with mana value less than or equal to Carmen's power from your graveyard to the battlefield.",
        )
        .targets(&[target(permanent_card_in_your_graveyard_up_to_carmens_power).optional()]),
    ],
    ..oracle::CARMEN_CRUEL_SKYMARCHER
};

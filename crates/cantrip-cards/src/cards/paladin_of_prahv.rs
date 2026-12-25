use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, forecast, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, triggers::this_deals_damage),
            effects::gain_matched_damage_life,
            "Whenever this creature deals damage, you gain that much life.",
        )
        .sums_per_subject()
        .damage_amount(),
        forecast::ability(
            "Forecast \u{2014} {1}{W}, Reveal this card from your hand: Whenever target creature deals damage this turn, you gain that much life. (Activate only during your upkeep and only once each turn.)",
            cost("{1}{W}"),
            &[targets::CREATURE],
            delayed::this_turn_watching_target_0,
        ),
    ],
    // Asked of the creature it watches, so "this creature" is the target; "you" is the player who activated the forecast ability,
    // whoever controls that creature (CR 603.7d-e).
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever target creature deals damage this turn, you gain that much life.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::PALADIN_OF_PRAHV
};

use cantrip_api::*;
use cantrip_mechanics::{attach, effects, forecast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "Enchanted creature doesn't untap during its controller's untap step" (CR 502.3): the Aura's own rule about it.
    untap_bans: &[attach::attached_to_it],
    abilities: &[forecast::ability(
        "Forecast \u{2014} {W}{U}, Reveal this card from your hand: Tap target creature. (Activate only during your upkeep and only once each turn.)",
        cost("{W}{U}"),
        &[targets::CREATURE],
        effects::tap_targets,
    )],
    ..oracle::PLUMES_OF_PEACE
};

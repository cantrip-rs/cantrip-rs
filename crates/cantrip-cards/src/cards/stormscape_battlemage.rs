use cantrip_api::*;
use cantrip_mechanics::{effects, kicker as kicked, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}")),
    optional_cost: Some(kicked::and_or(cost("{2}{B}"))),
    labels: &["Cast without its {2}{B} kicker", "Kicker {2}{B}: destroy target nonblack creature"],
    // The permanent keeps how the spell it was had been kicked (CR 400.7d, 702.33f).
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_amount::<3>, "When this creature enters, if it was kicked with its {W} kicker, you gain 3 life.")
            .condition(|q, asker| kicked::spell_kicked_with_first(q, asker.source)),
        triggered(
            THIS_ENTERS,
            effects::destroy_first_target_no_regen,
            "When this creature enters, if it was kicked with its {2}{B} kicker, destroy target nonblack creature. That creature can't be regenerated.",
        )
        .targets(&[targets::NONBLACK_CREATURE])
        .condition(|q, asker| kicked::spell_kicked_with_second(q, asker.source)),
    ],
    ..oracle::STORMSCAPE_BATTLEMAGE
};

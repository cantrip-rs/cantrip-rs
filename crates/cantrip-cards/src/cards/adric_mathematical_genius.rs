use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, targets};
use cantrip_oracle as oracle;

/// "Copy target activated or triggered ability you control. You may choose new targets for the copy." (CR 707.10, 707.10c)
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_ability(item.target(0), item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{U}, {T}"),
            copy_it,
            "{2}{U}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy.",
        )
        .targets(&[targets::YOUR_ACTIVATED_OR_TRIGGERED_ABILITY]),
        ability(
            cost("{1}{U}").and(SACRIFICE_THIS),
            |g, item| {
                counter_target_ability(g, item, 0);
                Ok(())
            },
            "Ultimate Sacrifice \u{2014} {1}{U}, Sacrifice Adric: Counter target activated or triggered ability.",
        )
        .targets(&[targets::ACTIVATED_OR_TRIGGERED_ABILITY]),
    ],
    ..oracle::ADRIC_MATHEMATICAL_GENIUS
};

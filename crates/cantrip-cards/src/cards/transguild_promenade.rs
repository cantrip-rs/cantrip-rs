use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "When this land enters, sacrifice it unless you pay {1}." (CR 603.1, 118.12a, 701.21a): the land's own trigger. Declining the
/// payment, or having no mana to pay with, sacrifices it.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::sacrifice_this_unless_pay(g, item, cost("{1}")),
            "When this land enters, sacrifice it unless you pay {1}.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::TRANSGUILD_PROMENADE
};

use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "When this land enters, sacrifice it unless you pay {1}." (CR 608.2c, 701.21a, 118.12): the shared `sacrifice_this_unless_pay`
/// with this land's {1}. It enters tapped (CR 614.1d) and taps for one mana of any color.
fn sacrifice_unless_pay_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{1}"))
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(triggers::THIS_ENTERS, sacrifice_unless_pay_one, "When this land enters, sacrifice it unless you pay {1}."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::ARCHWAY_COMMONS
};

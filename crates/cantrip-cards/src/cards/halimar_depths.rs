use cantrip_api::*;
use cantrip_mechanics::{library, mana, triggers};
use cantrip_oracle as oracle;

/// "When this land enters, look at the top three cards of your library, then put them back in any order." (CR 401.4, 701.20e).
fn look_at_the_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 3)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(triggers::THIS_ENTERS, look_at_the_top_three, "When this land enters, look at the top three cards of your library, then put them back in any order."),
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
    ],
    ..oracle::HALIMAR_DEPTHS
};

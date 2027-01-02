use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "If you control no creatures" (CR 603.4): asked as the end step begins and again as the trigger resolves.
fn you_control_no_creatures(q: &dyn Query, asker: &Asker) -> bool {
    !q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_END_STEP,
            effects::sacrifice_self,
            "At the beginning of the end step, if you control no creatures, sacrifice this land.",
        )
        .condition(you_control_no_creatures),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::THRAN_QUARRY
};

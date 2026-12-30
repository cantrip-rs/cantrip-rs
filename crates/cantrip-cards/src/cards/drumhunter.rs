use cantrip_api::*;
use cantrip_mechanics::{effects::may_draw_a_card, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "If you control a creature with power 5 or greater" (CR 603.4): asked as the end step begins and again as the trigger resolves.
fn you_control_creature_with_power_five(q: &dyn Query, asker: &Asker) -> bool {
    q.state()
        .battlefield()
        .iter()
        .any(|&id| q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|p| p >= 5))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_END_STEP,
            may_draw_a_card,
            "At the beginning of your end step, if you control a creature with power 5 or greater, you may draw a card.",
        )
        .condition(you_control_creature_with_power_five),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::DRUMHUNTER
};

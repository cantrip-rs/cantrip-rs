use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "If you control a creature with power 5 or greater", as the game is now (CR 208.1, layers applied; a creature with no power does
/// not count): an intervening "if", asked as the end step begins and again as the ability resolves (CR 603.4).
fn you_control_a_creature_with_power_five_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let c = q.chars(id);
        c.is(CardType::Creature) && c.power.is_some_and(|p| p >= 5)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_END_STEP,
            effects::may_gain_life_amount::<2>,
            "At the beginning of your end step, if you control a creature with power 5 or greater, you may gain 2 life.",
        )
        .condition(you_control_a_creature_with_power_five_or_greater),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::SUNSEED_NURTURER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {C} for each charge counter on this artifact. Spend this mana only on costs that contain {X}." (CR 605.1a,
/// 106.6, 107.3): counted as it activates.
fn add_per_charge_counter_for_x_costs(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let counters = g.obj(asker.source).counters(CounterKind::Charge);
    if counters > 0 {
        g.add_restricted_mana(asker.controller, Mana::C, counters as u32, ManaRestriction::XCosts);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_WITH_X_IN_ITS_MANA_COST,
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 2>,
            "Whenever you cast a spell with {X} in its mana cost, put two charge counters on this artifact.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            TAP,
            add_by(add_per_charge_counter_for_x_costs).only_for(ManaRestriction::XCosts),
            "{T}: Add {C} for each charge counter on this artifact. Spend this mana only on costs that contain {X}.",
        ),
    ],
    ..oracle::ELEMENTALISTS_PALETTE
};

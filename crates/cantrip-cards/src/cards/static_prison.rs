use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent an opponent controls until this enchantment leaves the battlefield. You get {E}{E}." (CR 610.3,
/// 107.14): the energy is gotten though the enchantment has left and nothing is exiled (CR 610.3b).
fn imprison_and_get_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target_until_leaves_effect(g, item)?;
    g.end_sentence();
    effects::you_get_energy::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            imprison_and_get_two_energy,
            "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield. You get {E}{E} (two energy counters).",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
        triggered(
            triggers::YOUR_FIRST_MAIN_PHASE,
            |g, item| effects::sacrifice_this_unless_pay(g, item, Cost::pay_energy(1)),
            "At the beginning of your first main phase, sacrifice this enchantment unless you pay {E}.",
        ),
    ],
    ..oracle::STATIC_PRISON
};

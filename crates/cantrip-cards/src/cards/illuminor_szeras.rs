use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Add an amount of {B} equal to the sacrificed creature's mana value." (CR 605.1a, 106.3, 202.3): the creature as it last
/// was on the battlefield, read from the cost's sacrifice (the cost is `CostPart(1)`, after the tap).
fn add_black_for_its_mana_value(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let sacrificed = g.mana_ability_cost_objects(CostPart(1));
    let amount = sacrificed.into_iter().map(|o| g.mana_value(o)).sum::<u32>();
    g.add_mana(asker.controller, Mana::B, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP.and(sacrifice(1, filters::another_creature)),
            add_by(add_black_for_its_mana_value),
            "Secrets of the Soul \u{2014} {T}, Sacrifice another creature: Add an amount of {B} equal to the sacrificed creature's mana value.",
        ),
    ],
    ..oracle::ILLUMINOR_SZERAS
};

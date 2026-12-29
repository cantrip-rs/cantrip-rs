use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Add X mana of any one color, where X is the number of petal counters on this artifact." (CR 608.2h, 106.4): the color is
/// chosen as the ability is activated; the counters are those it had as it was sacrificed to pay the cost, and none adds no
/// mana.
fn add_x_of_the_chosen_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g.obj(asker.source).counters(CounterKind::Petal) as u32;
    g.add_mana(asker.controller, color.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Petal as usize }>,
            "At the beginning of your upkeep, you may put a petal counter on this artifact.",
        ),
        mana_ability(
            TAP.and(SACRIFICE_THIS),
            add_by(add_x_of_the_chosen_color).choose_color(),
            "{T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of petal counters on this artifact.",
        ),
    ],
    ..oracle::LOTUS_BLOSSOM
};

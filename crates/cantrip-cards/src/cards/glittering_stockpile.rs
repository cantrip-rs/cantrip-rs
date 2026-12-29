use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {R}. Put a stash counter on this artifact." (CR 605.1a, 122.1): the counter is part of the mana ability.
fn add_red_and_a_stash_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::R, 1);
    g.add_counters(asker.source, CounterKind::Stash, 1);
    Ok(())
}

/// "Add X mana of any one color, where X is the number of stash counters on this artifact." (CR 608.2h, 106.4): the color is
/// chosen as the ability is activated; the counters are those it had as it was sacrificed to pay the cost, and none adds no
/// mana.
fn add_x_of_the_chosen_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g.obj(asker.source).counters(CounterKind::Stash) as u32;
    g.add_mana(asker.controller, color.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::R, 1).by(add_red_and_a_stash_counter), "{T}: Add {R}. Put a stash counter on this artifact."),
        mana_ability(
            TAP.and(SACRIFICE_THIS),
            add_by(add_x_of_the_chosen_color).choose_color(),
            "{T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of stash counters on this artifact.",
        ),
    ],
    ..oracle::GLITTERING_STOCKPILE
};

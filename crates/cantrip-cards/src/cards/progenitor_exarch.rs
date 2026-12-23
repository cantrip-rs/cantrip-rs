use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, incubate 3 X times" (CR 107.3m, 608.2c, 701.53a): X is the one the spell was cast with, which
/// the permanent keeps, so it is read from the permanent. Each incubate makes its own Incubator with three +1/+1 counters, and
/// an X of 0 makes none.
fn incubate_three_x_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    for _ in 0..x {
        tokens::incubate_n::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, incubate_three_x_times, "When this creature enters, incubate 3 X times."),
        ability(TAP, tokens::transform_target_incubator, "{T}: Transform target Incubator token you control.")
            .targets(&[tokens::INCUBATOR_YOU_CONTROL]),
    ],
    ..oracle::PROGENITOR_EXARCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

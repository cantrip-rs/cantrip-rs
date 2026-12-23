use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "If this creature is on the battlefield, it deals damage ..." (CR 608.2c): a Durkwood Tracker that has left deals none, not even with
/// the power it last had, and is dealt none.
fn bite_each_other_if_on_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        fight::this_and_first_target_bite_each_other(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}").and(TAP), bite_each_other_if_on_the_battlefield, "{1}{G}, {T}: If this creature is on the battlefield, it deals damage equal to its power to target attacking creature. That creature deals damage equal to its power to this creature.")
            .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::DURKWOOD_TRACKER
};

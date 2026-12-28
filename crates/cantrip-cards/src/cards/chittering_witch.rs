use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create a number of 1/1 black Rat creature tokens equal to the number of opponents you have" (CR 111.1, 608.2h): counted as
/// the ability resolves, players who have left the game not among them, all made at once.
fn rat_per_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::RAT, opponents)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            rat_per_opponent,
            "When this creature enters, create a number of 1/1 black Rat creature tokens equal to the number of opponents you have.",
        ),
        ability(
            cost("{1}{B}").and(sacrifice(1, targets::filters::creature)),
            effects::target_creature_gets::<-2, -2>,
            "{1}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::CHITTERING_WITCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];

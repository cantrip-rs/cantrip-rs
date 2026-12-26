use cantrip_api::*;
use cantrip_mechanics::{copy, monstrosity, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes monstrous, create a token that's a copy of this creature. (The token has no counters and isn't
/// monstrous.)" (CR 603.2, 701.37a-b, 111.1, 707.2): the token copies what this creature is as the ability resolves, with the
/// copiable values only, so it has no counters and is not monstrous. If the creature has left the battlefield, the copy is of it as
/// it last existed (CR 608.2h).
fn copy_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copy_of_it(g, item, |_, values| values)
}

const MONSTROSITY: &str = "{4}{G}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}{G}{G}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(
            triggers::THIS_BECOMES_MONSTROUS,
            copy_of_it,
            "When this creature becomes monstrous, create a token that's a copy of this creature. (The token has no counters and isn't monstrous.)",
        ),
    ],
    ..oracle::SPLITTING_SLIME
};

use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_oracle as oracle;

/// "If you gained 4 or more life this turn" (CR 603.4, 119.3): the life its controller has gained over the turn, however many
/// events it took and whatever life they lost beside it, asked as the end step begins and again as the ability resolves.
fn gained_four_or_more(q: &dyn Query, asker: &Asker) -> bool {
    q.history().life_gained(asker.controller) >= 4
}

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        tokens::create_an_angel,
        "At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying and vigilance.",
    )
    .condition(gained_four_or_more)],
    ..oracle::VALKYRIE_HARBINGER
};

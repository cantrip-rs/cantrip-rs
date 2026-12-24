use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control exactly one creature" (CR 603.4): checked when the end step begins and again as the ability resolves.
fn you_control_exactly_one_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.state().battlefield().iter().filter(|&&id| q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature)).count() == 1
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_a_demon,
        "At the beginning of your end step, if you control exactly one creature, create a 5/5 black Demon creature token with flying.",
    )
    .condition(you_control_exactly_one_creature)],
    ..oracle::DEMONIC_RISING
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];

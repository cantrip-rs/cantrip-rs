use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/0 red Gremlin artifact creature token (CR 111.4). Gimbal, Gremlin Prodigy makes it; its name is "Gremlin Token"
/// (the 2023 ruling on Gimbal), so the Gremlin it makes is one of the differently named artifact tokens it counts.
pub static GREMLIN_ARTIFACT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Gremlin)
};

/// "Create a 0/0 red Gremlin artifact creature token. Put X +1/+1 counters on it, where X is the number of differently named
/// artifact tokens you control" (CR 608.2h): the token is made first, and X is counted as the ability resolves, so the token
/// it just made counts itself (the 2023 ruling on Gimbal). The counters are put together as one event (CR 101.4).
fn create_a_gremlin_with_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &GREMLIN_ARTIFACT, 1)?;
    g.end_sentence();
    let x = tokens::differently_named_tokens_you_control(g, item.controller, Some(CardType::Artifact)) as i32;
    if x > 0 {
        let puts: Vec<(ObjectId, CounterKind, i32)> = made.iter().map(|&token| (token, CounterKind::PlusOne, x)).collect();
        g.add_counters_together(&puts);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_gremlin_with_counters,
        "At the beginning of your end step, create a 0/0 red Gremlin artifact creature token. Put X +1/+1 counters on it, where X is the number of differently named artifact tokens you control.",
    )],
    // "Artifact creatures you control have trample" (CR 613.1f, layer 6): judged on what the earlier layers made each
    // permanent, so an opponent's artifact creatures never have it.
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifact_creatures,
        statics::have_trample,
        "Artifact creatures you control have trample.",
    )],
    ..oracle::GIMBAL_GREMLIN_PRODIGY
};

pub static EXTRA: &[&CardDef] = &[&GREMLIN_ARTIFACT];
